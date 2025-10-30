use serde::{Deserialize, Serialize};

/// Unique identifier for a hook
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HookId(pub String);

/// Types of hooks supported by Claude Code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum HookType {
    SessionStart,
    UserPromptSubmit,
    PreToolUse,
    PostToolUse,
    Stop,
    SubagentStop,
}

impl HookType {
    /// Get all hook types
    pub fn all() -> Vec<HookType> {
        vec![
            HookType::SessionStart,
            HookType::UserPromptSubmit,
            HookType::PreToolUse,
            HookType::PostToolUse,
            HookType::Stop,
            HookType::SubagentStop,
        ]
    }

    /// Get string representation for stable IDs and serialization
    pub fn as_str(&self) -> &'static str {
        match self {
            HookType::SessionStart => "SessionStart",
            HookType::UserPromptSubmit => "UserPromptSubmit",
            HookType::PreToolUse => "PreToolUse",
            HookType::PostToolUse => "PostToolUse",
            HookType::Stop => "Stop",
            HookType::SubagentStop => "SubagentStop",
        }
    }

    /// Get display name for UI
    pub fn display_name(&self) -> &'static str {
        match self {
            HookType::SessionStart => "Session Start",
            HookType::UserPromptSubmit => "User Prompt Submit",
            HookType::PreToolUse => "Pre-Tool Use",
            HookType::PostToolUse => "Post-Tool Use",
            HookType::Stop => "Stop",
            HookType::SubagentStop => "Subagent Stop",
        }
    }
}

/// Hook configuration from settings.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hook {
    pub id: HookId,
    pub hook_type: HookType,
    pub matcher: String,
    pub command: String,
    pub enabled: bool,
    #[serde(skip)]
    pub metadata: HookMetadata,
}

/// Additional metadata about a hook
#[derive(Debug, Clone, Default)]
pub struct HookMetadata {
    pub name: Option<String>,
    pub description: Option<String>,
}

/// Hook registry containing all configured hooks
#[derive(Debug, Clone, Default)]
pub struct HookRegistry {
    pub session_start: Vec<Hook>,
    pub user_prompt_submit: Vec<Hook>,
    pub pre_tool_use: Vec<Hook>,
    pub post_tool_use: Vec<Hook>,
    pub stop: Vec<Hook>,
    pub subagent_stop: Vec<Hook>,
}

impl HookRegistry {
    /// Get all hooks of a specific type
    pub fn get_hooks(&self, hook_type: HookType) -> &[Hook] {
        match hook_type {
            HookType::SessionStart => &self.session_start,
            HookType::UserPromptSubmit => &self.user_prompt_submit,
            HookType::PreToolUse => &self.pre_tool_use,
            HookType::PostToolUse => &self.post_tool_use,
            HookType::Stop => &self.stop,
            HookType::SubagentStop => &self.subagent_stop,
        }
    }

    /// Get all hooks as a flat list
    pub fn all_hooks(&self) -> Vec<&Hook> {
        let mut hooks = Vec::new();
        hooks.extend(&self.session_start);
        hooks.extend(&self.user_prompt_submit);
        hooks.extend(&self.pre_tool_use);
        hooks.extend(&self.post_tool_use);
        hooks.extend(&self.stop);
        hooks.extend(&self.subagent_stop);
        hooks
    }

    /// Get all hooks as a mutable flat list
    pub fn all_hooks_mut(&mut self) -> Vec<&mut Hook> {
        let mut hooks = Vec::new();
        hooks.extend(&mut self.session_start);
        hooks.extend(&mut self.user_prompt_submit);
        hooks.extend(&mut self.pre_tool_use);
        hooks.extend(&mut self.post_tool_use);
        hooks.extend(&mut self.stop);
        hooks.extend(&mut self.subagent_stop);
        hooks
    }

    /// Find a hook by ID
    pub fn find_hook(&self, id: &HookId) -> Option<&Hook> {
        self.all_hooks().into_iter().find(|h| &h.id == id)
    }

    /// Total number of hooks
    pub fn total_count(&self) -> usize {
        self.all_hooks().len()
    }

    /// Count of enabled hooks
    pub fn enabled_count(&self) -> usize {
        self.all_hooks().iter().filter(|h| h.enabled).count()
    }
}

/// Status of a hook execution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    Pending,
    Running,
    Success,
    Failed,
}

/// Record of a hook execution
#[derive(Debug, Clone)]
pub struct HookExecution {
    pub hook_id: HookId,
    pub session_id: SessionId,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub trigger: String,
    pub status: ExecutionStatus,
    pub stdout: String,
    pub stderr: String,
    pub duration: Option<std::time::Duration>,
}

/// Unique identifier for a Claude Code session
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(pub String);

/// Information about a Claude Code session
#[derive(Debug, Clone)]
pub struct Session {
    pub id: SessionId,
    pub project_path: std::path::PathBuf,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub active: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_type_all() {
        let types = HookType::all();
        assert_eq!(types.len(), 6);
    }

    #[test]
    fn test_hook_registry_empty() {
        let registry = HookRegistry::default();
        assert_eq!(registry.total_count(), 0);
        assert_eq!(registry.enabled_count(), 0);
    }

    #[test]
    fn test_hook_type_display_names() {
        assert_eq!(HookType::SessionStart.display_name(), "Session Start");
        assert_eq!(HookType::PostToolUse.display_name(), "Post-Tool Use");
    }

    #[test]
    fn test_hook_type_as_str() {
        assert_eq!(HookType::SessionStart.as_str(), "SessionStart");
        assert_eq!(HookType::PostToolUse.as_str(), "PostToolUse");
        assert_eq!(HookType::UserPromptSubmit.as_str(), "UserPromptSubmit");
    }
}
