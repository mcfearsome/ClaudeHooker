use super::types::*;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Claude Code settings structure
#[derive(Debug, Deserialize)]
struct Settings {
    #[serde(default)]
    hooks: HooksConfig,
}

/// Hook configuration from settings.json
#[derive(Debug, Default, Deserialize)]
struct HooksConfig {
    #[serde(rename = "SessionStart", default)]
    session_start: Vec<HookMatcher>,
    #[serde(rename = "UserPromptSubmit", default)]
    user_prompt_submit: Vec<HookMatcher>,
    #[serde(rename = "PreToolUse", default)]
    pre_tool_use: Vec<HookMatcher>,
    #[serde(rename = "PostToolUse", default)]
    post_tool_use: Vec<HookMatcher>,
    #[serde(rename = "Stop", default)]
    stop: Vec<HookMatcher>,
    #[serde(rename = "SubagentStop", default)]
    subagent_stop: Vec<HookMatcher>,
}

/// Matcher entry containing pattern and hooks
#[derive(Debug, Deserialize)]
struct HookMatcher {
    matcher: String,
    hooks: Vec<HookCommand>,
}

/// Hook command structure
#[derive(Debug, Deserialize)]
struct HookCommand {
    #[serde(rename = "type")]
    _type: String,
    command: String,
}

/// Parse Claude Code settings.json file
pub fn parse_settings(path: &Path) -> Result<HookRegistry> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read settings file: {:?}", path))?;

    let settings: Settings = serde_json::from_str(&contents)
        .context("Failed to parse settings.json")?;

    let registry = HookRegistry {
        session_start: parse_hooks(HookType::SessionStart, settings.hooks.session_start),
        user_prompt_submit: parse_hooks(HookType::UserPromptSubmit, settings.hooks.user_prompt_submit),
        pre_tool_use: parse_hooks(HookType::PreToolUse, settings.hooks.pre_tool_use),
        post_tool_use: parse_hooks(HookType::PostToolUse, settings.hooks.post_tool_use),
        stop: parse_hooks(HookType::Stop, settings.hooks.stop),
        subagent_stop: parse_hooks(HookType::SubagentStop, settings.hooks.subagent_stop),
    };

    Ok(registry)
}

/// Convert hook matchers to Hook structs
fn parse_hooks(hook_type: HookType, matchers: Vec<HookMatcher>) -> Vec<Hook> {
    let mut hooks = Vec::new();

    for matcher in matchers {
        for (idx, hook_cmd) in matcher.hooks.iter().enumerate() {
            let hook_name = extract_hook_name(&hook_cmd.command);
            let hook_id = HookId(format!("{}:{}:{}", hook_type.as_str(), matcher.matcher, idx));

            hooks.push(Hook {
                id: hook_id,
                hook_type,
                matcher: matcher.matcher.clone(),
                command: hook_cmd.command.clone(),
                enabled: true, // TODO: Track enabled state separately
                metadata: HookMetadata {
                    name: Some(hook_name),
                    description: None,
                },
            });
        }
    }

    hooks
}

/// Extract hook name from command (e.g., "claudekit-hooks run lint-changed" -> "lint-changed")
fn extract_hook_name(command: &str) -> String {
    let parts: Vec<&str> = command.split_whitespace().collect();

    // Look for pattern: "claudekit-hooks run <name>"
    if parts.len() >= 3 && parts[0].contains("claudekit") && parts[1] == "run" {
        return parts[2].to_string();
    }

    // Fallback: use last part of command
    parts.last().map(|s| s.to_string()).unwrap_or_else(|| command.to_string())
}

/// Get the default settings.json path
pub fn get_settings_path() -> Result<PathBuf> {
    let home = dirs::home_dir()
        .context("Failed to find home directory")?;

    Ok(home.join(".claude").join("settings.json"))
}

/// Load hooks from default settings location
pub fn load_hooks() -> Result<HookRegistry> {
    let path = get_settings_path()?;
    parse_settings(&path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_extract_hook_name() {
        assert_eq!(
            extract_hook_name("claudekit-hooks run lint-changed"),
            "lint-changed"
        );
        assert_eq!(
            extract_hook_name("echo test"),
            "test"
        );
    }

    #[test]
    fn test_parse_empty_settings() {
        let temp_dir = TempDir::new().unwrap();
        let settings_path = temp_dir.path().join("settings.json");

        fs::write(&settings_path, r#"{"hooks": {}}"#).unwrap();

        let registry = parse_settings(&settings_path).unwrap();
        assert_eq!(registry.total_count(), 0);
    }

    #[test]
    fn test_parse_settings_with_hooks() {
        let temp_dir = TempDir::new().unwrap();
        let settings_path = temp_dir.path().join("settings.json");

        let json = r#"{
            "hooks": {
                "PostToolUse": [
                    {
                        "matcher": "Write",
                        "hooks": [
                            {
                                "type": "command",
                                "command": "claudekit-hooks run lint-changed"
                            }
                        ]
                    }
                ]
            }
        }"#;

        fs::write(&settings_path, json).unwrap();

        let registry = parse_settings(&settings_path).unwrap();
        assert_eq!(registry.total_count(), 1);
        assert_eq!(registry.post_tool_use.len(), 1);

        let hook = &registry.post_tool_use[0];
        assert_eq!(hook.hook_type, HookType::PostToolUse);
        assert_eq!(hook.matcher, "Write");
        assert_eq!(hook.metadata.name, Some("lint-changed".to_string()));
    }
}
