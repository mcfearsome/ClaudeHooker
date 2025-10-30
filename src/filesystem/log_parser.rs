use crate::hooks::{HookType, SessionId};
use lazy_static::lazy_static;
use regex::Regex;
use tracing::debug;

lazy_static! {
    /// Regex to match hook execution trigger lines
    /// Example: "[DEBUG] Getting matching hook commands for PostToolUse with query: Write"
    static ref HOOK_TRIGGER_RE: Regex = Regex::new(
        r"\[DEBUG\] Getting matching hook commands for (\w+) with query: (.+)"
    )
    .unwrap();

    /// Regex to match number of hooks matched
    /// Example: "[DEBUG] Matched 3 unique hooks for query "Write" (3 before deduplication)"
    static ref HOOKS_MATCHED_RE: Regex = Regex::new(
        r#"\[DEBUG\] Matched (\d+) unique hooks for query "([^"]+)"(?: \(\d+ before deduplication\))?"#
    )
    .unwrap();

    /// Regex to match PreToolUse execution
    /// Example: "[DEBUG] executePreToolHooks called for tool: Bash"
    static ref PRE_TOOL_HOOK_RE: Regex = Regex::new(
        r"\[DEBUG\] executePreToolHooks called for tool: (\w+)"
    )
    .unwrap();

    /// Regex to match PostToolUse execution
    /// Example: "[DEBUG] executePostToolHooks called for tool: Bash"
    static ref POST_TOOL_HOOK_RE: Regex = Regex::new(
        r"\[DEBUG\] executePostToolHooks called for tool: (\w+)"
    )
    .unwrap();
}

/// Parse a single log line for hook-related events
pub fn parse_log_line(line: &str, _session_id: &SessionId) -> Option<LogEvent> {
    // Check for hook trigger
    if let Some(caps) = HOOK_TRIGGER_RE.captures(line) {
        let hook_type_str = caps.get(1)?.as_str();
        let tool_or_query = caps.get(2)?.as_str();

        let hook_type = parse_hook_type(hook_type_str)?;

        debug!(
            "Detected hook trigger: {:?} for {}",
            hook_type, tool_or_query
        );

        return Some(LogEvent::HookTriggered {
            hook_type,
            trigger: tool_or_query.to_string(),
        });
    }

    // Check for hooks matched count
    if let Some(caps) = HOOKS_MATCHED_RE.captures(line) {
        let count: usize = caps.get(1)?.as_str().parse().ok()?;
        let query = caps.get(2)?.as_str();

        debug!("Detected {} hooks matched for query: {}", count, query);

        return Some(LogEvent::HooksMatched {
            count,
            query: query.to_string(),
        });
    }

    // Check for PreToolUse execution
    if let Some(caps) = PRE_TOOL_HOOK_RE.captures(line) {
        let tool = caps.get(1)?.as_str();

        debug!("Detected PreToolUse hook execution for: {}", tool);

        return Some(LogEvent::HookExecuted {
            hook_type: HookType::PreToolUse,
            tool: tool.to_string(),
        });
    }

    // Check for PostToolUse execution
    if let Some(caps) = POST_TOOL_HOOK_RE.captures(line) {
        let tool = caps.get(1)?.as_str();

        debug!("Detected PostToolUse hook execution for: {}", tool);

        return Some(LogEvent::HookExecuted {
            hook_type: HookType::PostToolUse,
            tool: tool.to_string(),
        });
    }

    None
}

/// Events parsed from debug log lines
#[derive(Debug, Clone)]
pub enum LogEvent {
    /// Hook was triggered
    HookTriggered {
        hook_type: HookType,
        trigger: String,
    },

    /// Number of hooks matched
    HooksMatched { count: usize, query: String },

    /// Hook was executed
    HookExecuted { hook_type: HookType, tool: String },
}

/// Parse a hook type string to enum
fn parse_hook_type(s: &str) -> Option<HookType> {
    match s {
        "SessionStart" => Some(HookType::SessionStart),
        "UserPromptSubmit" => Some(HookType::UserPromptSubmit),
        "PreToolUse" => Some(HookType::PreToolUse),
        "PostToolUse" => Some(HookType::PostToolUse),
        "Stop" => Some(HookType::Stop),
        "SubagentStop" => Some(HookType::SubagentStop),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hook_trigger() {
        let line = "[DEBUG] Getting matching hook commands for PostToolUse with query: Write";
        let session_id = SessionId("test-session".to_string());

        let event = parse_log_line(line, &session_id);
        assert!(matches!(
            event,
            Some(LogEvent::HookTriggered {
                hook_type: HookType::PostToolUse,
                ..
            })
        ));
    }

    #[test]
    fn test_parse_hooks_matched() {
        let line = "[DEBUG] Matched 3 unique hooks for query \"Write\"";
        let session_id = SessionId("test-session".to_string());

        let event = parse_log_line(line, &session_id);
        assert!(matches!(
            event,
            Some(LogEvent::HooksMatched {
                count: 3,
                ..
            })
        ));
    }

    #[test]
    fn test_parse_pre_tool_hook_execution() {
        let line = "[DEBUG] executePreToolHooks called for tool: Bash";
        let session_id = SessionId("test-session".to_string());

        let event = parse_log_line(line, &session_id);
        assert!(matches!(
            event,
            Some(LogEvent::HookExecuted {
                hook_type: HookType::PreToolUse,
                ..
            })
        ));
    }

    #[test]
    fn test_parse_hook_type() {
        assert!(matches!(parse_hook_type("PostToolUse"), Some(HookType::PostToolUse)));
        assert!(matches!(parse_hook_type("SessionStart"), Some(HookType::SessionStart)));
        assert!(matches!(parse_hook_type("Invalid"), None));
    }
}
