//! Hook state management for dynamic enable/disable
//!
//! Manages the hook-state.json file that tracks enabled/disabled state
//! and original hook commands for wrapped hooks.

use crate::hooks::HookId;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// State of a single hook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookState {
    /// Whether the hook is currently enabled
    pub enabled: bool,

    /// The original command before wrapping
    pub original_command: String,

    /// Hook type (SessionStart, PreToolUse, etc.)
    pub hook_type: String,

    /// Matcher pattern
    pub matcher: String,
}

/// Complete hook state for all wrapped hooks
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HookStateRegistry {
    /// Map of HookId -> HookState
    pub hooks: HashMap<String, HookState>,

    /// Path to backup of original settings.json
    pub original_settings_backup: Option<PathBuf>,

    /// Timestamp when hooks were wrapped
    pub wrapped_at: Option<String>,
}

impl HookStateRegistry {
    /// Get the path to the hook state file
    pub fn state_file_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".claude/claudehooker/hook-state.json"))
    }

    /// Get the directory for ClaudeHooker data
    pub fn claudehooker_dir() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".claude/claudehooker"))
    }

    /// Load hook state from disk
    pub fn load() -> Result<Self> {
        let path = Self::state_file_path()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;

        if !path.exists() {
            // No state file yet, return empty registry
            return Ok(Self::default());
        }

        let contents = std::fs::read_to_string(&path)
            .context("Failed to read hook state file")?;

        let registry: Self = serde_json::from_str(&contents)
            .context("Failed to parse hook state JSON")?;

        Ok(registry)
    }

    /// Save hook state to disk (atomic)
    pub fn save(&self) -> Result<()> {
        let dir = Self::claudehooker_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;

        // Create directory if needed
        std::fs::create_dir_all(&dir)
            .context("Failed to create ClaudeHooker directory")?;

        let path = dir.join("hook-state.json");

        // Atomic write: temp file + rename
        let temp_path = dir.join("hook-state.json.tmp");

        let contents = serde_json::to_string_pretty(self)
            .context("Failed to serialize hook state")?;

        std::fs::write(&temp_path, contents)
            .context("Failed to write temp state file")?;

        std::fs::rename(&temp_path, &path)
            .context("Failed to atomically update state file")?;

        tracing::info!("Saved hook state ({} hooks)", self.hooks.len());
        Ok(())
    }

    /// Set hook enabled state
    pub fn set_enabled(&mut self, hook_id: &HookId, enabled: bool) -> Result<()> {
        let hook_state = self.hooks.get_mut(&hook_id.0)
            .ok_or_else(|| anyhow::anyhow!("Hook not found in state: {}", hook_id.0))?;

        hook_state.enabled = enabled;
        Ok(())
    }

    /// Check if a hook is enabled
    pub fn is_enabled(&self, hook_id: &HookId) -> bool {
        self.hooks.get(&hook_id.0)
            .map(|h| h.enabled)
            .unwrap_or(true) // Default to enabled if not found
    }

    /// Add a hook to the registry
    pub fn add_hook(&mut self, hook_id: HookId, state: HookState) {
        self.hooks.insert(hook_id.0, state);
    }

    /// Check if hooks are currently wrapped
    pub fn is_wrapped(&self) -> bool {
        !self.hooks.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_state_serialization() {
        let mut registry = HookStateRegistry::default();

        registry.add_hook(
            HookId("PreToolUse:Read:0".to_string()),
            HookState {
                enabled: true,
                original_command: "echo test".to_string(),
                hook_type: "PreToolUse".to_string(),
                matcher: "Read".to_string(),
            },
        );

        // Serialize and deserialize
        let json = serde_json::to_string(&registry).unwrap();
        let parsed: HookStateRegistry = serde_json::from_str(&json).unwrap();

        assert_eq!(registry.hooks.len(), parsed.hooks.len());
        assert!(parsed.is_wrapped());
    }

    #[test]
    fn test_set_enabled() {
        let mut registry = HookStateRegistry::default();
        let hook_id = HookId("test:hook:0".to_string());

        registry.add_hook(
            hook_id.clone(),
            HookState {
                enabled: true,
                original_command: "test".to_string(),
                hook_type: "Test".to_string(),
                matcher: "*".to_string(),
            },
        );

        assert!(registry.is_enabled(&hook_id));

        registry.set_enabled(&hook_id, false).unwrap();
        assert!(!registry.is_enabled(&hook_id));
    }
}
