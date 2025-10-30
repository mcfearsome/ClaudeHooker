pub mod log_parser;

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use anyhow::{Context, Result};
use tracing::{debug, warn};

/// Type alias for notify event results
type NotifyResult = Result<Event, notify::Error>;

/// Events from the filesystem watcher
#[derive(Debug, Clone)]
pub enum FSEvent {
    /// New debug log file created (new Claude Code session started)
    NewDebugLog { session_id: String, path: PathBuf },

    /// Debug log file modified (session activity)
    DebugLogModified { session_id: String, path: PathBuf },

    /// Settings file modified (hook configuration changed)
    SettingsChanged { path: PathBuf },

    /// Other filesystem event (ignored but logged)
    Other,
}

/// Scan ~/.claude/debug/ for existing Claude Code sessions
pub fn discover_active_sessions() -> Vec<(String, PathBuf)> {
    let debug_dir = dirs::home_dir()
        .map(|h| h.join(".claude/debug"))
        .filter(|p| p.exists());

    let debug_dir = match debug_dir {
        Some(dir) => dir,
        None => {
            tracing::debug!("Debug directory not found");
            return Vec::new();
        }
    };

    let mut sessions = Vec::new();

    if let Ok(entries) = std::fs::read_dir(debug_dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            // Look for <uuid>.txt files (actual format of Claude Code debug logs)
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if filename.ends_with(".txt") {
                    // Extract session ID from filename: <uuid>.txt
                    if let Some(session_id) = filename.strip_suffix(".txt") {
                        // Validate it looks like a UUID or session ID
                        if session_id.len() > 8 && session_id.contains('-') {
                            tracing::info!("Discovered existing session: {}", session_id);
                            sessions.push((session_id.to_string(), path));
                        }
                    }
                }
            }
        }
    }

    sessions
}

/// Filesystem watcher using macOS FSEvents API
pub struct FilesystemWatcher {
    _watcher: RecommendedWatcher,
    receiver: Receiver<NotifyResult>,
}

impl FilesystemWatcher {
    /// Create a new filesystem watcher
    ///
    /// Watches:
    /// - ~/.claude/debug/ for new debug logs
    /// - ~/.claude/settings.json for configuration changes
    pub fn new() -> Result<Self> {
        let (tx, rx): (Sender<NotifyResult>, Receiver<NotifyResult>) = channel();

        let mut watcher = RecommendedWatcher::new(
            move |res| {
                if let Err(e) = tx.send(res) {
                    warn!("Failed to send filesystem event: {}", e);
                }
            },
            notify::Config::default(),
        )
        .context("Failed to create filesystem watcher")?;

        // Get paths to watch
        let home = dirs::home_dir().context("Failed to get home directory")?;
        let debug_dir = home.join(".claude").join("debug");
        let settings_file = home.join(".claude").join("settings.json");

        // Watch debug directory for new sessions
        if debug_dir.exists() {
            watcher
                .watch(&debug_dir, RecursiveMode::NonRecursive)
                .with_context(|| format!("Failed to watch debug directory: {:?}", debug_dir))?;
            debug!("Watching debug directory: {:?}", debug_dir);
        } else {
            warn!("Debug directory does not exist: {:?}", debug_dir);
        }

        // Watch settings file for configuration changes
        if settings_file.exists() {
            watcher
                .watch(&settings_file, RecursiveMode::NonRecursive)
                .with_context(|| format!("Failed to watch settings file: {:?}", settings_file))?;
            debug!("Watching settings file: {:?}", settings_file);
        } else {
            warn!("Settings file does not exist: {:?}", settings_file);
        }

        Ok(Self {
            _watcher: watcher,
            receiver: rx,
        })
    }

    /// Get the next filesystem event (non-blocking)
    ///
    /// Returns None if no events are available
    pub fn try_next(&self) -> Option<FSEvent> {
        match self.receiver.try_recv() {
            Ok(Ok(event)) => Some(Self::process_event(event)),
            Ok(Err(e)) => {
                warn!("Filesystem watcher error: {}", e);
                None
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                warn!("Filesystem watcher disconnected");
                None
            }
        }
    }

    /// Extract session ID from debug log file path
    fn extract_session_id(path: &Path) -> String {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string()
    }

    /// Process a notify event into our FSEvent type
    fn process_event(event: Event) -> FSEvent {
        let path = event.paths.first().cloned().unwrap_or_default();

        match event.kind {
            EventKind::Create(_) => {
                if path.extension().is_some_and(|ext| ext == "txt") {
                    let session_id = Self::extract_session_id(path.as_path());
                    debug!("New debug log detected: {} at {:?}", session_id, path);
                    FSEvent::NewDebugLog { session_id, path }
                } else {
                    FSEvent::Other
                }
            }

            EventKind::Modify(_) => {
                if path.ends_with("settings.json") {
                    debug!("Settings file modified: {:?}", path);
                    FSEvent::SettingsChanged { path }
                } else if path.extension().is_some_and(|ext| ext == "txt") {
                    let session_id = Self::extract_session_id(path.as_path());
                    FSEvent::DebugLogModified { session_id, path }
                } else {
                    FSEvent::Other
                }
            }

            _ => FSEvent::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_id_extraction() {
        let path = PathBuf::from("/Users/test/.claude/debug/abc-123-def-456.txt");
        let session_id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap();

        assert_eq!(session_id, "abc-123-def-456");
    }

    #[test]
    fn test_settings_path_detection() {
        let path = PathBuf::from("/Users/test/.claude/settings.json");
        assert!(path.ends_with("settings.json"));
    }
}

