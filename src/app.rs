use crate::filesystem::{FSEvent, log_parser::LogEvent};
use crate::hooks::{ClaudeHookerConfig, HookId, HookRegistry, HookType, SessionId, SettingsModifier};
use iced::{
    widget::{checkbox, column, container, row, scrollable, text},
    Application, Command, Element, Subscription, Theme,
};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

/// Main application state
pub struct ClaudeHookerApp {
    hook_registry: HookRegistry,
    config: ClaudeHookerConfig,
    loading: bool,
    error: Option<String>,
    recent_events: VecDeque<HookEvent>,
    active_sessions: HashMap<SessionId, PathBuf>,
    session_positions: HashMap<SessionId, u64>,
}

/// Hook execution event for display
#[derive(Debug, Clone)]
pub struct HookEvent {
    pub session_id: SessionId,
    pub hook_type: HookType,
    pub trigger: String,
    pub count: usize,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Messages that can be sent to update the application
#[derive(Debug, Clone)]
pub enum Message {
    HooksLoaded(Result<HookRegistry, String>),
    ConfigLoaded(Result<ClaudeHookerConfig, String>),
    FileSystemEvent(FSEvent),
    ToggleHook(HookId),
    Tick,
}

impl Application for ClaudeHookerApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        tracing::info!("Initializing ClaudeHooker application");

        let app = Self {
            hook_registry: HookRegistry::default(),
            config: ClaudeHookerConfig::default(),
            loading: true,
            error: None,
            recent_events: VecDeque::with_capacity(100),
            active_sessions: HashMap::new(),
            session_positions: HashMap::new(),
        };

        // Load hooks and config asynchronously
        let load_hooks = Command::perform(
            async {
                crate::hooks::parser::load_hooks()
                    .map_err(|e| e.to_string())
            },
            Message::HooksLoaded,
        );

        let load_config = Command::perform(
            async {
                ClaudeHookerConfig::load()
                    .map_err(|e| e.to_string())
            },
            Message::ConfigLoaded,
        );

        (app, Command::batch(vec![load_hooks, load_config]))
    }

    fn title(&self) -> String {
        String::from("ClaudeHooker - Claude Code Hook Monitor")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::HooksLoaded(result) => {
                self.loading = false;
                match result {
                    Ok(registry) => {
                        self.hook_registry = registry;

                        // Apply enabled/disabled state from config
                        self.apply_config_to_registry();

                        tracing::info!(
                            "Loaded {} hooks ({} enabled)",
                            self.hook_registry.total_count(),
                            self.hook_registry.enabled_count()
                        );
                        self.error = None;
                    }
                    Err(e) => {
                        tracing::error!("Failed to load hooks: {}", e);
                        self.error = Some(e);
                    }
                }
            }

            Message::ConfigLoaded(result) => {
                match result {
                    Ok(config) => {
                        tracing::info!(
                            "Loaded ClaudeHooker config ({} hooks disabled)",
                            config.disabled_hooks.len()
                        );
                        self.config = config;
                        // Re-apply config to any loaded hooks
                        self.apply_config_to_registry();
                    }
                    Err(e) => {
                        tracing::warn!("Failed to load ClaudeHooker config: {}", e);
                        // Not fatal, continue with default config
                    }
                }
            }

            Message::ToggleHook(hook_id) => {
                let now_enabled = self.config.toggle_hook(&hook_id);

                // Modify Claude Code's settings.json
                let settings_result = if now_enabled {
                    SettingsModifier::enable_hook(&hook_id)
                } else {
                    SettingsModifier::disable_hook(&hook_id)
                };

                // Save ClaudeHooker config
                let config_result = self.config.save();

                // Check results
                match (settings_result, config_result) {
                    (Ok(_), Ok(_)) => {
                        tracing::info!(
                            "Hook {} is now {} (settings.json updated)",
                            hook_id.0,
                            if now_enabled { "enabled" } else { "disabled" }
                        );

                        // Update hook registry
                        self.apply_config_to_registry();

                        // Reload hooks to reflect settings.json changes
                        return Command::perform(
                            async {
                                crate::hooks::parser::load_hooks()
                                    .map_err(|e| e.to_string())
                            },
                            Message::HooksLoaded,
                        );
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        tracing::error!("Failed to toggle hook: {}", e);
                        // Revert toggle
                        self.config.toggle_hook(&hook_id);
                        self.apply_config_to_registry();
                    }
                }
            }

            Message::FileSystemEvent(fs_event) => {
                match fs_event {
                    FSEvent::NewDebugLog { session_id, path } => {
                        tracing::info!("New Claude Code session detected: {}", session_id);
                        self.active_sessions.insert(SessionId(session_id.clone()), path);
                    }

                    FSEvent::DebugLogModified { session_id, path } => {
                        // Parse new log lines for hook events
                        self.parse_and_track_hooks(&session_id, &path);
                    }

                    FSEvent::SettingsChanged { path: _ } => {
                        tracing::info!("Settings changed, reloading hooks");
                        // Reload hooks asynchronously
                        return Command::perform(
                            async {
                                crate::hooks::parser::load_hooks()
                                    .map_err(|e| e.to_string())
                            },
                            Message::HooksLoaded,
                        );
                    }

                    FSEvent::Other => {}
                }
            }

            Message::Tick => {
                // Periodic update for any time-based operations
            }
        }

        Command::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            filesystem_events(),
            iced::time::every(std::time::Duration::from_secs(1)).map(|_| Message::Tick),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        if self.loading {
            return container(text("Loading hooks..."))
                .padding(20)
                .center_x()
                .center_y()
                .into();
        }

        if let Some(error) = &self.error {
            return container(
                column![
                    text("Error loading hooks").size(24),
                    text(error).size(14),
                ]
                .spacing(10)
            )
            .padding(20)
            .center_x()
            .center_y()
            .into();
        }

        // Main UI: Display hooks by type with recent activity
        let content = column![
            // Header
            container(
                row![
                    text("ClaudeHooker").size(28),
                    text(format!(
                        " - {} hooks ({} enabled)",
                        self.hook_registry.total_count(),
                        self.hook_registry.enabled_count()
                    ))
                    .size(16)
                ]
                .spacing(10)
            )
            .padding(20),

            // Recent activity section
            container(self.render_recent_activity())
                .padding(20),

            // Hook list
            scrollable(
                column(
                    HookType::all()
                        .into_iter()
                        .map(|hook_type| self.render_hook_type(hook_type))
                        .collect::<Vec<_>>()
                )
                .spacing(20)
                .padding(20)
            )
        ]
        .spacing(0);

        container(content)
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

impl ClaudeHookerApp {
    /// Parse debug log file and track hook execution events
    ///
    /// Efficiently reads only new lines since last parse using file position tracking
    fn parse_and_track_hooks(&mut self, session_id: &str, path: &PathBuf) {
        use std::io::{BufRead, BufReader, Seek, SeekFrom};
        use std::fs::File;

        let session = SessionId(session_id.to_string());

        // Open log file
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!("Failed to open log file {:?}: {}", path, e);
                return;
            }
        };

        // Get file size
        let file_size = match file.metadata() {
            Ok(m) => m.len(),
            Err(_) => return,
        };

        // Get last read position for this session
        let last_pos = self.session_positions.get(&session).copied().unwrap_or(0);

        // If first time reading this file, read last 8KB instead of entire file
        let start_pos = if last_pos == 0 {
            file_size.saturating_sub(8192) // Read last ~8KB (roughly 100 lines)
        } else {
            last_pos // Read from where we left off
        };

        // Seek to start position
        if file.seek(SeekFrom::Start(start_pos)).is_err() {
            return;
        }

        let reader = BufReader::new(file);
        let lines: Vec<String> = reader
            .lines()
            .map_while(Result::ok)
            .collect();

        // Update position for next read
        self.session_positions.insert(session.clone(), file_size);

        // Track if we found a hook trigger followed by match count
        let mut pending_trigger: Option<(HookType, String)> = None;

        for line in &lines {
            if let Some(log_event) = crate::filesystem::log_parser::parse_log_line(line, &session) {
                match log_event {
                    LogEvent::HookTriggered { hook_type, trigger } => {
                        pending_trigger = Some((hook_type, trigger));
                    }

                    LogEvent::HooksMatched { count, query: _ } => {
                        if let Some((hook_type, trigger)) = pending_trigger.take() {
                            if count > 0 {
                                // Record the hook execution
                                let event = HookEvent {
                                    session_id: session.clone(),
                                    hook_type,
                                    trigger: trigger.clone(),
                                    count,
                                    timestamp: chrono::Utc::now(),
                                };

                                tracing::info!(
                                    "Hook execution: {:?} triggered by '{}' ({} hooks)",
                                    hook_type,
                                    trigger,
                                    count
                                );

                                self.recent_events.push_front(event);

                                // Keep only last 100 events
                                if self.recent_events.len() > 100 {
                                    self.recent_events.pop_back();
                                }
                            }
                        }
                    }

                    _ => {}
                }
            }
        }
    }

    /// Apply ClaudeHooker config to hook registry (set enabled/disabled state)
    fn apply_config_to_registry(&mut self) {
        for hook in self.hook_registry.all_hooks_mut() {
            hook.enabled = !self.config.is_hook_disabled(&hook.id);
        }
    }

    /// Render recent hook execution activity
    fn render_recent_activity(&self) -> Element<'_, Message> {
        if self.recent_events.is_empty() {
            return container(
                column![
                    text("Recent Activity").size(20),
                    text("No hook executions detected yet").size(14)
                ]
                .spacing(10)
            )
            .into();
        }

        let header = text(format!("Recent Activity ({} events)", self.recent_events.len())).size(20);

        let events = column(
            self.recent_events
                .iter()
                .take(10)
                .map(|event| {
                    text(format!(
                        "🔹 {} - {} triggered by {} ({} hooks)",
                        event.timestamp.format("%H:%M:%S"),
                        event.hook_type.display_name(),
                        event.trigger,
                        event.count
                    ))
                    .size(14)
                    .into()
                })
                .collect::<Vec<_>>()
        )
        .spacing(5);

        container(
            column![header, events]
                .spacing(10)
        )
        .into()
    }

    /// Render a section for a specific hook type
    fn render_hook_type(&self, hook_type: HookType) -> Element<'_, Message> {
        let hooks = self.hook_registry.get_hooks(hook_type);

        if hooks.is_empty() {
            return container(text("")).into();
        }

        let header = text(format!(
            "{} ({})",
            hook_type.display_name(),
            hooks.len()
        ))
        .size(20);

        let hook_list = column(
            hooks
                .iter()
                .map(|hook| {
                    let name = hook.metadata.name.as_deref()
                        .unwrap_or("unknown");

                    let hook_id = hook.id.clone();

                    row![
                        checkbox("", hook.enabled)
                            .on_toggle(move |_| Message::ToggleHook(hook_id.clone())),
                        text(format!("{} → {}", hook.matcher, name))
                            .size(14)
                    ]
                    .spacing(10)
                    .into()
                })
                .collect::<Vec<_>>()
        )
        .spacing(5);

        container(
            column![header, hook_list]
                .spacing(10)
        )
        .padding(10)
        .into()
    }
}

/// Subscription for filesystem events using FSEvents API
fn filesystem_events() -> Subscription<Message> {
    use iced::subscription;

    struct FSEventState {
        watcher: Option<crate::filesystem::FilesystemWatcher>,
    }

    subscription::unfold(
        std::any::TypeId::of::<FSEventState>(),
        FSEventState { watcher: None },
        |mut state| async move {
            // Initialize watcher on first call
            if state.watcher.is_none() {
                match crate::filesystem::FilesystemWatcher::new() {
                    Ok(watcher) => {
                        tracing::info!("Filesystem watcher initialized");
                        state.watcher = Some(watcher);
                    }
                    Err(e) => {
                        tracing::error!("Failed to initialize filesystem watcher: {}", e);
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                        return (Message::Tick, state);
                    }
                }
            }

            // Poll for filesystem events
            if let Some(watcher) = &state.watcher {
                if let Some(event) = watcher.try_next() {
                    return (Message::FileSystemEvent(event), state);
                }
            }

            // No events, sleep briefly to avoid busy-wait
            tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
            (Message::Tick, state)
        },
    )
}
