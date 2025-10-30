use std::path::PathBuf;
use std::process::Command;

/// Information about the currently focused terminal
#[derive(Debug, Clone)]
pub struct TerminalContext {
    pub app_name: String,
    pub working_directory: Option<PathBuf>,
    pub window_title: Option<String>,
}

/// Terminal detector using macOS Accessibility API
pub struct TerminalDetector;

impl TerminalDetector {
    /// Detect the currently focused terminal application
    pub fn detect_active_terminal() -> Option<TerminalContext> {
        // Get focused application info
        let app_name = Self::get_focused_app_name()?;
        let bundle_id = Self::get_focused_app_bundle_id();

        // Check if it's a terminal using bundle ID (more reliable) or app name (fallback)
        let terminal_type = if let Some(ref bundle) = bundle_id {
            Self::get_terminal_type_from_bundle(bundle)
        } else {
            None
        };

        let terminal_type = terminal_type.or_else(|| {
            if Self::is_terminal_app(&app_name) {
                Some(app_name.clone())
            } else {
                None
            }
        })?;

        // Extract working directory based on terminal type
        let working_directory = Self::extract_working_directory(&terminal_type);

        Some(TerminalContext {
            app_name: terminal_type.clone(),
            working_directory,
            window_title: None, // TODO: Extract window title if needed
        })
    }

    /// Get the name of the focused application using AppleScript
    ///
    /// Uses AppleScript instead of Accessibility API to avoid permission requirements
    /// for initial implementation
    fn get_focused_app_name() -> Option<String> {
        let script = r#"
            tell application "System Events"
                set frontApp to name of first application process whose frontmost is true
                return frontApp
            end tell
        "#;

        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .ok()?;

        if output.status.success() {
            let app_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Some(app_name)
        } else {
            None
        }
    }

    /// Get the bundle identifier of the focused application
    fn get_focused_app_bundle_id() -> Option<String> {
        let script = r#"
            tell application "System Events"
                set frontApp to first application process whose frontmost is true
                get bundle identifier of frontApp
            end tell
        "#;

        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .ok()?;

        if output.status.success() {
            let bundle_id = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !bundle_id.is_empty() && bundle_id != "missing value" {
                return Some(bundle_id);
            }
        }

        None
    }

    /// Map bundle identifier to terminal type
    fn get_terminal_type_from_bundle(bundle_id: &str) -> Option<String> {
        match bundle_id {
            "dev.warp.Warp-Stable" => Some("Warp".to_string()),
            "com.googlecode.iterm2" => Some("iTerm2".to_string()),
            "com.apple.Terminal" => Some("Terminal".to_string()),
            "org.alacritty" => Some("Alacritty".to_string()),
            "net.kovidgoyal.kitty" => Some("kitty".to_string()),
            "co.zeit.hyper" => Some("Hyper".to_string()),
            "com.github.wez.wezterm" => Some("WezTerm".to_string()),
            _ => None,
        }
    }

    /// Check if an application is a supported terminal
    fn is_terminal_app(app_name: &str) -> bool {
        matches!(
            app_name,
            "Warp" | "stable" | "iTerm2" | "Terminal" | "Alacritty" | "kitty" | "Hyper" | "WezTerm"
        )
    }

    /// Extract working directory from terminal application
    fn extract_working_directory(app_name: &str) -> Option<PathBuf> {
        match app_name {
            "Warp" => Self::extract_warp_pwd(),
            "iTerm2" => Self::extract_iterm2_pwd(),
            "Terminal" => Self::extract_terminal_pwd(),
            _ => Self::extract_generic_pwd(),
        }
    }

    /// Extract working directory from Warp terminal
    fn extract_warp_pwd() -> Option<PathBuf> {
        // Try environment variable first
        if let Ok(pwd) = std::env::var("WARP_CWD") {
            return Some(PathBuf::from(pwd));
        }

        // Fallback to generic method
        Self::extract_generic_pwd()
    }

    /// Extract working directory from iTerm2 using AppleScript
    fn extract_iterm2_pwd() -> Option<PathBuf> {
        let script = r#"
            tell application "iTerm2"
                tell current session of current window
                    get variable named "session.path"
                end tell
            end tell
        "#;

        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .ok()?;

        if output.status.success() {
            let path_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path_str.is_empty() && path_str != "missing value" {
                return Some(PathBuf::from(path_str));
            }
        }

        // Fallback to generic
        Self::extract_generic_pwd()
    }

    /// Extract working directory from Terminal.app using window title
    fn extract_terminal_pwd() -> Option<PathBuf> {
        let script = r#"
            tell application "Terminal"
                get custom title of front window
            end tell
        "#;

        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .ok()?;

        if output.status.success() {
            let title = String::from_utf8_lossy(&output.stdout).trim().to_string();
            // Terminal.app window titles often show: "username@host: /path/to/dir"
            if let Some((_prefix, path)) = title.split_once(": ") {
                return Some(PathBuf::from(path));
            }
        }

        // Fallback to generic
        Self::extract_generic_pwd()
    }

    /// Generic fallback using process inspection
    fn extract_generic_pwd() -> Option<PathBuf> {
        // Try to get current working directory from environment
        // This works if ClaudeHooker is launched from the same shell
        if let Ok(pwd) = std::env::var("PWD") {
            let path = PathBuf::from(pwd);
            if path.exists() {
                return Some(path);
            }
        }

        // Last resort: use home directory
        dirs::home_dir()
    }

    /// Check if a directory is a project directory
    ///
    /// Re-exported from crate::project module
    pub fn has_claude_project(directory: &std::path::Path) -> bool {
        crate::project::is_project_directory(directory)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_terminal_app() {
        assert!(TerminalDetector::is_terminal_app("Warp"));
        assert!(TerminalDetector::is_terminal_app("stable")); // Warp's process name
        assert!(TerminalDetector::is_terminal_app("iTerm2"));
        assert!(TerminalDetector::is_terminal_app("Terminal"));
        assert!(!TerminalDetector::is_terminal_app("Safari"));
        assert!(!TerminalDetector::is_terminal_app("Chrome"));
    }

    #[test]
    fn test_has_claude_project() {
        let home = dirs::home_dir().unwrap();

        // Home directory has .claude
        assert!(TerminalDetector::has_claude_project(&home));

        // Current directory (ClaudeHooker) has .git
        let current = std::env::current_dir().unwrap();
        assert!(TerminalDetector::has_claude_project(&current));

        // Random directory likely doesn't have project markers
        let random = PathBuf::from("/tmp");
        assert!(!TerminalDetector::has_claude_project(&random));
    }
}
