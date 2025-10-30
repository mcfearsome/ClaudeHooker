use super::types::HookId;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

/// ClaudeHooker's own configuration (separate from Claude Code settings.json)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClaudeHookerConfig {
    /// Set of hook IDs that are disabled
    pub disabled_hooks: HashSet<String>,
}

impl ClaudeHookerConfig {
    /// Load ClaudeHooker configuration
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;

        if !path.exists() {
            // No config file yet, return default (all hooks enabled)
            return Ok(Self::default());
        }

        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read ClaudeHooker config: {:?}", path))?;

        let config: Self = serde_json::from_str(&contents)
            .context("Failed to parse ClaudeHooker config")?;

        Ok(config)
    }

    /// Save ClaudeHooker configuration atomically
    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;

        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .context("Failed to create ClaudeHooker config directory")?;
        }

        // Serialize configuration
        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize ClaudeHooker config")?;

        // Atomic write: write to temp file, then rename
        let temp_path = path.with_extension("json.tmp");

        fs::write(&temp_path, json)
            .with_context(|| format!("Failed to write temp config: {:?}", temp_path))?;

        fs::rename(&temp_path, &path)
            .with_context(|| format!("Failed to rename config: {:?} -> {:?}", temp_path, path))?;

        tracing::info!("ClaudeHooker config saved to {:?}", path);

        Ok(())
    }

    /// Get configuration file path
    fn config_path() -> Result<PathBuf> {
        let home = dirs::home_dir().context("Failed to find home directory")?;
        Ok(home.join(".claude-hooker").join("config.json"))
    }

    /// Check if a hook is disabled
    pub fn is_hook_disabled(&self, hook_id: &HookId) -> bool {
        self.disabled_hooks.contains(&hook_id.0)
    }

    /// Toggle a hook's enabled state
    pub fn toggle_hook(&mut self, hook_id: &HookId) -> bool {
        if self.disabled_hooks.contains(&hook_id.0) {
            // Currently disabled, enable it
            self.disabled_hooks.remove(&hook_id.0);
            true // Now enabled
        } else {
            // Currently enabled, disable it
            self.disabled_hooks.insert(hook_id.0.clone());
            false // Now disabled
        }
    }

    /// Disable a hook
    pub fn disable_hook(&mut self, hook_id: &HookId) {
        self.disabled_hooks.insert(hook_id.0.clone());
    }

    /// Enable a hook
    pub fn enable_hook(&mut self, hook_id: &HookId) {
        self.disabled_hooks.remove(&hook_id.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_toggle_hook() {
        let mut config = ClaudeHookerConfig::default();
        let hook_id = HookId("test:hook:0".to_string());

        // Initially enabled (not in disabled set)
        assert!(!config.is_hook_disabled(&hook_id));

        // Toggle to disabled
        let enabled = config.toggle_hook(&hook_id);
        assert!(!enabled);
        assert!(config.is_hook_disabled(&hook_id));

        // Toggle back to enabled
        let enabled = config.toggle_hook(&hook_id);
        assert!(enabled);
        assert!(!config.is_hook_disabled(&hook_id));
    }

    #[test]
    fn test_enable_disable_hook() {
        let mut config = ClaudeHookerConfig::default();
        let hook_id = HookId("test:hook:0".to_string());

        config.disable_hook(&hook_id);
        assert!(config.is_hook_disabled(&hook_id));

        config.enable_hook(&hook_id);
        assert!(!config.is_hook_disabled(&hook_id));
    }
}
