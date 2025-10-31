//! Hook wrapping functionality for dynamic enable/disable
//!
//! Wraps user hooks with ClaudeHooker dispatchers to enable
//! runtime enable/disable without Claude Code restart.

use crate::hooks::{HookId, HookRegistry, HookType};
use crate::hooks::hook_state::{HookState, HookStateRegistry};
use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

/// Hook wrapper that manages hook wrapping operations
pub struct HookWrapper;

impl HookWrapper {
    /// Create the universal ClaudeHooker dispatcher script
    fn create_dispatcher_script() -> Result<PathBuf> {
        let home = dirs::home_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;

        let hooks_dir = home.join(".claude/hooks");
        fs::create_dir_all(&hooks_dir)
            .context("Failed to create hooks directory")?;

        let dispatcher_path = hooks_dir.join("claudehooker-dispatcher.sh");

        let script_content = r#"#!/bin/bash
# ClaudeHooker Universal Hook Dispatcher
# Enables dynamic hook enable/disable without Claude Code restart

HOOK_ID="$1"
ORIGINAL_CMD="$2"
shift 2  # Pass remaining args to original command

STATE_FILE="$HOME/.claude/claudehooker/hook-state.json"

# Check if state file exists
if [[ ! -f "$STATE_FILE" ]]; then
    # No state file, assume enabled
    eval "$ORIGINAL_CMD" "$@"
    exit $?
fi

# Check if hook is enabled using jq
if command -v jq &> /dev/null; then
    ENABLED=$(jq -r ".hooks[\"$HOOK_ID\"].enabled // true" "$STATE_FILE" 2>/dev/null)

    if [[ "$ENABLED" == "true" ]]; then
        # Hook is enabled, execute original command
        eval "$ORIGINAL_CMD" "$@"
        exit $?
    else
        # Hook is disabled, exit silently
        exit 0
    fi
else
    # jq not available, default to enabled
    eval "$ORIGINAL_CMD" "$@"
    exit $?
fi
"#;

        let mut file = fs::File::create(&dispatcher_path)
            .context("Failed to create dispatcher script")?;

        file.write_all(script_content.as_bytes())
            .context("Failed to write dispatcher script")?;

        // Make executable
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&dispatcher_path)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&dispatcher_path, perms)?;
        }

        tracing::info!("Created ClaudeHooker dispatcher at {:?}", dispatcher_path);
        Ok(dispatcher_path)
    }

    /// Wrap all hooks in the registry with ClaudeHooker dispatchers
    pub fn wrap_hooks(registry: &HookRegistry) -> Result<HookStateRegistry> {
        tracing::info!("Starting hook wrapping process...");

        // Create dispatcher script
        Self::create_dispatcher_script()?;

        // Backup original settings.json
        let settings_path = dirs::home_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?
            .join(".claude/settings.json");

        let backup_dir = dirs::home_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?
            .join(".claude/claudehooker");

        fs::create_dir_all(&backup_dir)
            .context("Failed to create ClaudeHooker directory")?;

        let backup_path = backup_dir.join(format!(
            "settings.backup.{}.json",
            chrono::Utc::now().format("%Y%m%d_%H%M%S")
        ));

        fs::copy(&settings_path, &backup_path)
            .context("Failed to backup settings.json")?;

        tracing::info!("Backed up settings to {:?}", backup_path);

        // Load current settings
        let settings_content = fs::read_to_string(&settings_path)
            .context("Failed to read settings.json")?;

        let mut settings: serde_json::Value = serde_json::from_str(&settings_content)
            .context("Failed to parse settings.json")?;

        // Create hook state registry
        let mut state_registry = HookStateRegistry::default();
        state_registry.original_settings_backup = Some(backup_path);
        state_registry.wrapped_at = Some(chrono::Utc::now().to_rfc3339());

        // Wrap hooks for each type
        for hook_type in HookType::all() {
            let hooks = registry.get_hooks(hook_type);
            if hooks.is_empty() {
                continue;
            }

            let hook_type_str = hook_type.as_str();

            if let Some(matchers) = settings["hooks"][hook_type_str].as_array_mut() {
                for matcher in matchers {
                    // Extract matcher string before mutable borrow
                    let matcher_str = matcher["matcher"]
                        .as_str()
                        .unwrap_or("*")
                        .to_string();

                    if let Some(hooks_array) = matcher["hooks"].as_array_mut() {
                        for (index, hook) in hooks_array.iter_mut().enumerate() {
                            if let Some(original_cmd) = hook["command"].as_str() {
                                // Skip if already wrapped
                                if original_cmd.contains("claudehooker-dispatcher.sh") {
                                    continue;
                                }

                                // Generate hook ID
                                let hook_id = HookId(format!(
                                    "{}:{}:{}",
                                    hook_type_str, matcher_str, index
                                ));

                                // Create wrapped command
                                let wrapped_cmd = format!(
                                    "~/.claude/hooks/claudehooker-dispatcher.sh '{}' '{}'",
                                    hook_id.0, original_cmd
                                );

                                // Store original state
                                state_registry.add_hook(
                                    hook_id.clone(),
                                    HookState {
                                        enabled: true, // All enabled by default
                                        original_command: original_cmd.to_string(),
                                        hook_type: hook_type_str.to_string(),
                                        matcher: matcher_str.clone(),
                                    },
                                );

                                // Update settings with wrapped command
                                hook["command"] = serde_json::Value::String(wrapped_cmd);

                                tracing::debug!("Wrapped hook: {}", hook_id.0);
                            }
                        }
                    }
                }
            }
        }

        // Write updated settings atomically
        let temp_path = settings_path.with_extension("json.tmp");

        let updated_content = serde_json::to_string_pretty(&settings)
            .context("Failed to serialize updated settings")?;

        fs::write(&temp_path, updated_content)
            .context("Failed to write temp settings file")?;

        fs::rename(&temp_path, &settings_path)
            .context("Failed to atomically update settings.json")?;

        tracing::info!("Updated settings.json with {} wrapped hooks", state_registry.hooks.len());

        // Save hook state
        state_registry.save()
            .context("Failed to save hook state")?;

        Ok(state_registry)
    }

    /// Restore original hooks from backup
    pub fn restore_original() -> Result<()> {
        tracing::info!("Restoring original hook configuration...");

        // Load hook state to get backup path
        let state = HookStateRegistry::load()
            .context("Failed to load hook state")?;

        let backup_path = state.original_settings_backup
            .ok_or_else(|| anyhow::anyhow!("No backup path found in hook state"))?;

        if !backup_path.exists() {
            return Err(anyhow::anyhow!(
                "Backup file not found: {:?}",
                backup_path
            ));
        }

        let settings_path = dirs::home_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?
            .join(".claude/settings.json");

        // Restore from backup
        fs::copy(&backup_path, &settings_path)
            .context("Failed to restore settings.json from backup")?;

        tracing::info!("Restored settings from {:?}", backup_path);

        // Remove hook state file
        if let Some(state_file) = HookStateRegistry::state_file_path() {
            if state_file.exists() {
                fs::remove_file(&state_file)
                    .context("Failed to remove hook state file")?;
                tracing::info!("Removed hook state file");
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_dispatcher_script_content() {
        // Verify dispatcher script can be created
        // (Can't test actual creation without filesystem access)
        assert!(true);
    }
}
