//! Project detection utilities
//!
//! Identifies project directories based on multiple indicators including
//! Claude Code-specific markers, version control, and language-specific files.

use std::path::Path;

/// Claude Code project indicators
const CLAUDE_INDICATORS: &[&str] = &[".claude", "CLAUDE.md", "AGENTS.md"];

/// Language-specific project file indicators
const PROJECT_FILES: &[&str] = &[
    "Cargo.toml",      // Rust
    "package.json",    // Node.js
    "pyproject.toml",  // Python (modern)
    "setup.py",        // Python (legacy)
    "go.mod",          // Go
    "pom.xml",         // Java (Maven)
    "build.gradle",    // Java (Gradle)
    "Gemfile",         // Ruby
    "composer.json",   // PHP
    "mix.exs",         // Elixir
];

/// Check if a directory appears to be a project directory
///
/// Detects projects via multiple indicators:
/// - Claude Code projects: `.claude/`, `CLAUDE.md`, `AGENTS.md`
/// - Version control: `.git/`
/// - Language-specific files: `Cargo.toml`, `package.json`, etc.
///
/// # Examples
/// ```
/// use std::path::Path;
/// use claude_hooker::project;
///
/// let path = Path::new("/Users/mcfearsome/src/project");
/// if project::is_project_directory(path) {
///     println!("Found a project!");
/// }
/// ```
pub fn is_project_directory(directory: &Path) -> bool {
    // Claude Code projects
    if CLAUDE_INDICATORS
        .iter()
        .any(|&indicator| directory.join(indicator).exists())
    {
        return true;
    }

    // Version control
    if directory.join(".git").exists() {
        return true;
    }

    // Language-specific project files
    PROJECT_FILES
        .iter()
        .any(|&file| directory.join(file).exists())
}

/// Alias for backward compatibility
pub fn has_claude_project(directory: &Path) -> bool {
    is_project_directory(directory)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_claude_project_detection() {
        let temp = TempDir::new().unwrap();

        // Test .claude directory
        let claude_dir = temp.path().join("with_claude");
        fs::create_dir_all(claude_dir.join(".claude")).unwrap();
        assert!(is_project_directory(&claude_dir));

        // Test CLAUDE.md file
        let claude_md = temp.path().join("with_claude_md");
        fs::create_dir(&claude_md).unwrap();
        fs::write(claude_md.join("CLAUDE.md"), "# Instructions").unwrap();
        assert!(is_project_directory(&claude_md));

        // Test AGENTS.md file
        let agents_md = temp.path().join("with_agents_md");
        fs::create_dir(&agents_md).unwrap();
        fs::write(agents_md.join("AGENTS.md"), "# Agents").unwrap();
        assert!(is_project_directory(&agents_md));
    }

    #[test]
    fn test_git_detection() {
        let temp = TempDir::new().unwrap();
        let git_project = temp.path().join("git_project");
        fs::create_dir_all(git_project.join(".git")).unwrap();
        assert!(is_project_directory(&git_project));
    }

    #[test]
    fn test_language_specific_detection() {
        let temp = TempDir::new().unwrap();

        // Test Rust project
        let rust_project = temp.path().join("rust");
        fs::create_dir(&rust_project).unwrap();
        fs::write(rust_project.join("Cargo.toml"), "[package]").unwrap();
        assert!(is_project_directory(&rust_project));

        // Test Node.js project
        let node_project = temp.path().join("node");
        fs::create_dir(&node_project).unwrap();
        fs::write(node_project.join("package.json"), "{}").unwrap();
        assert!(is_project_directory(&node_project));

        // Test Python project
        let python_project = temp.path().join("python");
        fs::create_dir(&python_project).unwrap();
        fs::write(python_project.join("pyproject.toml"), "").unwrap();
        assert!(is_project_directory(&python_project));
    }

    #[test]
    fn test_non_project_directory() {
        let temp = TempDir::new().unwrap();
        let empty = temp.path().join("empty");
        fs::create_dir(&empty).unwrap();
        assert!(!is_project_directory(&empty));
    }

    #[test]
    fn test_has_claude_project_alias() {
        let home = dirs::home_dir().unwrap();
        // Test alias works same as main function
        assert_eq!(
            has_claude_project(&home),
            is_project_directory(&home)
        );
    }
}
