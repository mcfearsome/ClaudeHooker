use super::parser::get_settings_path;
use super::types::HookId;
use anyhow::{Context, Result};
use serde_json::Value;
use std::fs;
use tracing::{debug, info};

/// Modify Claude Code's settings.json to enable/disable hooks
pub struct SettingsModifier;

impl SettingsModifier {
    /// Disable a hook in settings.json
    ///
    /// Removes the hook from the settings file by:
    /// 1. Parsing hook ID (format: "HookType:Matcher:Index")
    /// 2. Finding the hook in settings.json
    /// 3. Removing it from the hooks array
    /// 4. Writing back atomically with backup
    pub fn disable_hook(hook_id: &HookId) -> Result<()> {
        let (hook_type, matcher, index) = Self::parse_hook_id(&hook_id.0)?;

        Self::modify_settings(|settings| {
            Self::remove_hook_at_index(settings, &hook_type, &matcher, index)
        })
    }

    /// Enable a hook in settings.json
    ///
    /// For now, this is a no-op because we don't store the original hook definition.
    /// In practice, users should keep hooks in settings.json and use disable to remove them.
    pub fn enable_hook(_hook_id: &HookId) -> Result<()> {
        // TODO: Need to store original hook definitions to re-enable
        // For MVP, users need to manually re-add hooks to settings.json
        info!("Enable not yet implemented - please manually add hook to settings.json");
        Ok(())
    }

    /// Modify settings.json with a transformation function
    fn modify_settings<F>(modifier: F) -> Result<()>
    where
        F: FnOnce(&mut Value) -> Result<()>,
    {
        let settings_path = get_settings_path()?;

        // Create backup
        let backup_path = settings_path.with_extension("json.backup");
        fs::copy(&settings_path, &backup_path)
            .context("Failed to create settings backup")?;
        debug!("Created settings backup at {:?}", backup_path);

        // Read current settings
        let contents = fs::read_to_string(&settings_path)
            .context("Failed to read settings.json")?;

        let mut settings: Value = serde_json::from_str(&contents)
            .context("Failed to parse settings.json")?;

        // Apply modification
        modifier(&mut settings)?;

        // Validate (ensure it serializes)
        let json = serde_json::to_string_pretty(&settings)
            .context("Failed to serialize settings")?;

        // Atomic write
        let temp_path = settings_path.with_extension("json.tmp");
        fs::write(&temp_path, &json)
            .context("Failed to write temp settings")?;

        fs::rename(&temp_path, &settings_path)
            .context("Failed to rename temp settings")?;

        info!("Settings updated successfully");

        Ok(())
    }

    /// Remove a hook at specific index from settings
    fn remove_hook_at_index(
        settings: &mut Value,
        hook_type: &str,
        matcher: &str,
        index: usize,
    ) -> Result<()> {
        let hooks_obj = settings
            .get_mut("hooks")
            .and_then(|v| v.as_object_mut())
            .context("No hooks object in settings")?;

        let hook_array = hooks_obj
            .get_mut(hook_type)
            .and_then(|v| v.as_array_mut())
            .context(format!("No {} array in hooks", hook_type))?;

        // Find the matcher entry
        for matcher_entry in hook_array.iter_mut() {
            if let Some(entry_matcher) = matcher_entry.get("matcher").and_then(|v| v.as_str()) {
                if entry_matcher == matcher {
                    // Found the right matcher, remove hook at index
                    if let Some(hooks) = matcher_entry.get_mut("hooks").and_then(|v| v.as_array_mut()) {
                        if index < hooks.len() {
                            hooks.remove(index);
                            debug!("Removed hook at {}:{}:{}", hook_type, matcher, index);
                            return Ok(());
                        }
                    }
                }
            }
        }

        Err(anyhow::anyhow!(
            "Hook not found: {}:{}:{}",
            hook_type,
            matcher,
            index
        ))
    }

    /// Parse hook ID into components
    ///
    /// Format: "HookType:Matcher:Index"
    /// Example: "PostToolUse:Write|Edit|MultiEdit:0"
    fn parse_hook_id(id: &str) -> Result<(String, String, usize)> {
        let parts: Vec<&str> = id.split(':').collect();

        if parts.len() != 3 {
            return Err(anyhow::anyhow!("Invalid hook ID format: {}", id));
        }

        let hook_type = parts[0].to_string();
        let matcher = parts[1].to_string();
        let index: usize = parts[2]
            .parse()
            .context(format!("Invalid index in hook ID: {}", id))?;

        Ok((hook_type, matcher, index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hook_id() {
        let (hook_type, matcher, index) = SettingsModifier::parse_hook_id("PostToolUse:Write|Edit:2")
            .unwrap();

        assert_eq!(hook_type, "PostToolUse");
        assert_eq!(matcher, "Write|Edit");
        assert_eq!(index, 2);
    }

    #[test]
    fn test_parse_invalid_hook_id() {
        let result = SettingsModifier::parse_hook_id("Invalid");
        assert!(result.is_err());
    }
}
