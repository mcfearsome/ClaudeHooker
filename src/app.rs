use crate::filesystem::{FSEvent, log_parser::LogEvent};
use crate::hooks::{ClaudeHookerConfig, HookId, HookRegistry, HookType, SessionId, SettingsModifier, HookStateRegistry, HookWrapper};
use crate::terminal::{TerminalContext, TerminalDetector};
use iced::{
    widget::{button, checkbox, column, container, row, scrollable, text},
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
    active_terminal: Option<TerminalContext>,
    last_project_context: Option<TerminalContext>, // Persists when focus leaves terminal
    selected_event: Option<HookEvent>, // For log viewing
    dispatcher_installed: bool, // Whether project-local hooks dispatcher is set up
    show_installer_prompt: bool, // Whether to show installer UI
    hook_state: Option<HookStateRegistry>, // State for wrapped hooks (dynamic enable/disable)
    hooks_wrapped: bool, // Whether hooks are currently wrapped with dispatchers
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
    TerminalChanged(Option<TerminalContext>),
    EventClicked(HookEvent),
    CloseEventDetails,
    InstallDispatcher,
    DispatcherInstallResult(Result<String, String>),
    DismissInstallerPrompt,
    WrapHooks,
    WrapHooksResult(Result<HookStateRegistry, String>),
    RestoreOriginalHooks,
    RestoreResult(Result<String, String>),
    Tick,
}

impl Application for ClaudeHookerApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        tracing::info!("Initializing ClaudeHooker application");

        // Discover existing Claude Code sessions
        let existing_sessions = crate::filesystem::discover_active_sessions();
        let mut active_sessions = HashMap::new();

        for (session_id, path) in existing_sessions {
            active_sessions.insert(SessionId(session_id), path);
        }

        // Check if project-local hooks dispatcher is installed
        let dispatcher_installed = Self::is_dispatcher_installed();

        // Load hook state if hooks are wrapped
        let hook_state = HookStateRegistry::load().ok();
        let hooks_wrapped = hook_state.as_ref().map(|s| s.is_wrapped()).unwrap_or(false);

        let app = Self {
            hook_registry: HookRegistry::default(),
            config: ClaudeHookerConfig::default(),
            loading: true,
            error: None,
            recent_events: VecDeque::with_capacity(100),
            active_sessions,
            session_positions: HashMap::new(),
            active_terminal: None,
            last_project_context: None,
            selected_event: None,
            dispatcher_installed,
            show_installer_prompt: !dispatcher_installed, // Show prompt if not installed
            hook_state,
            hooks_wrapped,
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
                // If hooks are wrapped, use dynamic enable/disable
                if self.hooks_wrapped {
                    if let Some(ref mut hook_state) = self.hook_state {
                        let currently_enabled = hook_state.is_enabled(&hook_id);
                        let now_enabled = !currently_enabled;

                        // Update hook state
                        if let Err(e) = hook_state.set_enabled(&hook_id, now_enabled) {
                            tracing::error!("Failed to set hook state: {}", e);
                            self.error = Some(format!("❌ Failed to toggle hook: {}", e));
                            return Command::none();
                        }

                        // Save state to disk
                        if let Err(e) = hook_state.save() {
                            tracing::error!("Failed to save hook state: {}", e);
                            self.error = Some(format!("❌ Failed to save state: {}", e));
                            return Command::none();
                        }

                        tracing::info!(
                            "Hook {} is now {} (dynamic - no restart needed)",
                            hook_id.0,
                            if now_enabled { "enabled" } else { "disabled" }
                        );

                        // Update UI immediately - no reload needed!
                        self.apply_config_to_registry();
                    }
                } else {
                    // Original mode: modify settings.json (requires restart)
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
                                "Hook {} is now {} (settings.json updated - restart required)",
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

            Message::TerminalChanged(terminal_ctx) => {
                if let Some(ref ctx) = terminal_ctx {
                    tracing::info!(
                        "Terminal changed: {} at {:?}",
                        ctx.app_name,
                        ctx.working_directory
                    );

                    if let Some(ref dir) = ctx.working_directory {
                        if TerminalDetector::has_claude_project(dir) {
                            tracing::info!("Claude Code project detected at {:?}", dir);
                        }
                    }

                    // Update last known project context
                    self.last_project_context = Some(ctx.clone());
                }
                // Update active terminal (may be None if focus left terminal)
                self.active_terminal = terminal_ctx;
            }

            Message::EventClicked(event) => {
                tracing::info!("Event clicked: {:?} / {}", event.hook_type, event.trigger);
                self.selected_event = Some(event);
            }

            Message::CloseEventDetails => {
                self.selected_event = None;
            }

            Message::InstallDispatcher => {
                tracing::info!("Installing project-local hooks dispatcher...");

                // Run installation asynchronously
                return Command::perform(
                    async {
                        Self::install_dispatcher()
                            .map(|_| "Dispatcher installed successfully! Restart Claude Code to activate.".to_string())
                            .map_err(|e| format!("Installation failed: {}", e))
                    },
                    Message::DispatcherInstallResult,
                );
            }

            Message::DispatcherInstallResult(result) => {
                match result {
                    Ok(msg) => {
                        tracing::info!("Dispatcher installation successful");
                        self.dispatcher_installed = true;
                        self.show_installer_prompt = false;
                        self.error = Some(msg); // Show success message in error area temporarily
                    }
                    Err(err) => {
                        tracing::error!("Dispatcher installation failed: {}", err);
                        self.error = Some(format!("❌ Installation failed: {}", err));
                    }
                }
            }

            Message::DismissInstallerPrompt => {
                self.show_installer_prompt = false;
            }

            Message::WrapHooks => {
                tracing::info!("Wrapping hooks with ClaudeHooker dispatchers...");

                let registry = self.hook_registry.clone();

                // Run wrapping asynchronously
                return Command::perform(
                    async move {
                        HookWrapper::wrap_hooks(&registry)
                            .map_err(|e| e.to_string())
                    },
                    Message::WrapHooksResult,
                );
            }

            Message::WrapHooksResult(result) => {
                match result {
                    Ok(state_registry) => {
                        tracing::info!("Hooks successfully wrapped");
                        self.hook_state = Some(state_registry);
                        self.hooks_wrapped = true;
                        self.error = Some("✅ Hooks wrapped! Enable/disable now works instantly (no restart needed)".to_string());
                    }
                    Err(err) => {
                        tracing::error!("Hook wrapping failed: {}", err);
                        self.error = Some(format!("❌ Wrapping failed: {}", err));
                    }
                }
            }

            Message::RestoreOriginalHooks => {
                tracing::info!("Restoring original hooks...");

                // Run restore asynchronously
                return Command::perform(
                    async {
                        HookWrapper::restore_original()
                            .map(|_| "Original hooks restored! Restart Claude Code to apply.".to_string())
                            .map_err(|e| e.to_string())
                    },
                    Message::RestoreResult,
                );
            }

            Message::RestoreResult(result) => {
                match result {
                    Ok(msg) => {
                        tracing::info!("Hooks successfully restored");
                        self.hook_state = None;
                        self.hooks_wrapped = false;
                        self.error = Some(msg);

                        // Reload hooks from restored settings
                        return Command::perform(
                            async {
                                crate::hooks::parser::load_hooks()
                                    .map_err(|e| e.to_string())
                            },
                            Message::HooksLoaded,
                        );
                    }
                    Err(err) => {
                        tracing::error!("Hook restoration failed: {}", err);
                        self.error = Some(format!("❌ Restore failed: {}", err));
                    }
                }
            }

            Message::Tick => {
                // Periodic terminal detection happens in subscription
            }
        }

        Command::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            filesystem_events(),
            terminal_detection(),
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

        // If event is selected, show event details view
        if let Some(ref event) = self.selected_event {
            return self.render_event_details(event);
        }

        // Installer prompt banner (if needed)
        let installer_prompt = if self.show_installer_prompt {
            Some(
                container(
                    row![
                        text("💡 Project-Local Hooks Available!").size(16),
                        text("Install dispatcher to enable per-project hooks").size(14),
                        button(text("Install").size(14))
                            .on_press(Message::InstallDispatcher),
                        button(text("Dismiss").size(14))
                            .on_press(Message::DismissInstallerPrompt),
                    ]
                    .spacing(15)
                )
                .padding(15)
                .style(iced::theme::Container::Box)
            )
        } else {
            None
        };

        // Main UI: Display hooks by type with recent activity
        let mut content_items = vec![
            // Header with mode indicator and controls
            container(
                column![
                    row![
                        text("ClaudeHooker").size(28),
                        text(format!(
                            " - {} hooks ({} enabled)",
                            self.hook_registry.total_count(),
                            self.hook_registry.enabled_count()
                        ))
                        .size(16)
                    ]
                    .spacing(10),

                    // Mode control row
                    row![
                        text(if self.hooks_wrapped {
                            "🔄 Mode: Dynamic (instant enable/disable)"
                        } else {
                            "⚙️  Mode: Original (restart required)"
                        })
                        .size(14),

                        if self.hooks_wrapped {
                            button(text("Restore Original").size(14))
                                .on_press(Message::RestoreOriginalHooks)
                        } else {
                            button(text("Enable Dynamic Mode").size(14))
                                .on_press(Message::WrapHooks)
                        },
                    ]
                    .spacing(15)
                ]
                .spacing(10)
            )
            .padding(20)
            .into(),
        ];

        // Add installer prompt if needed
        if let Some(prompt) = installer_prompt {
            content_items.push(prompt.into());
        }

        // Add remaining UI sections
        content_items.extend(vec![
            // Active terminal section
            container(self.render_active_terminal())
                .padding(20)
                .into(),

            // Recent activity section
            container(self.render_recent_activity())
                .padding(20)
                .into(),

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
            .into(),
        ]);

        let content = column(content_items).spacing(0);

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
            if self.hooks_wrapped {
                // Use hook state for wrapped mode (dynamic)
                hook.enabled = self.hook_state
                    .as_ref()
                    .map(|state| state.is_enabled(&hook.id))
                    .unwrap_or(true);
            } else {
                // Use config for original mode (requires restart)
                hook.enabled = !self.config.is_hook_disabled(&hook.id);
            }
        }
    }

    /// Render active terminal information
    fn render_active_terminal(&self) -> Element<'_, Message> {
        // Use active terminal if present, otherwise show last known project
        let display_context = self.active_terminal.as_ref()
            .or(self.last_project_context.as_ref());

        if let Some(terminal) = display_context {
            let is_active = self.active_terminal.is_some();
            let status_marker = if is_active { "🟢" } else { "🔵" };

            let terminal_info = text(format!(
                "{} Terminal: {} {}",
                status_marker,
                terminal.app_name,
                if is_active { "(active)" } else { "(last seen)" }
            )).size(16);

            let project_info = if let Some(ref dir) = terminal.working_directory {
                let has_project = TerminalDetector::has_claude_project(dir);
                let dir_str = dir.to_string_lossy();

                if has_project {
                    text(format!("📁 Project: {} ✅", dir_str)).size(14)
                } else {
                    text(format!("📁 Directory: {}", dir_str)).size(14)
                }
            } else {
                text("📁 Working directory: Unknown").size(14)
            };

            container(
                column![
                    text("Active Context").size(20),
                    terminal_info,
                    project_info,
                ]
                .spacing(5)
            )
            .into()
        } else {
            container(
                column![
                    text("Active Context").size(20),
                    text("No terminal detected - focus a terminal window").size(14)
                ]
                .spacing(5)
            )
            .into()
        }
    }

    /// Render event details view (full screen)
    fn render_event_details(&self, event: &HookEvent) -> Element<'_, Message> {
        // Get log file path for this session
        let log_path = self.active_sessions.get(&event.session_id);

        // Extract hook output from debug log
        let log_output = log_path
            .and_then(|path| self.extract_hook_output(path, event))
            .unwrap_or_else(|| "Log output not available".to_string());

        container(
            column![
                // Header with close button
                container(
                    row![
                        button(text("← Back").size(16))
                            .on_press(Message::CloseEventDetails),
                        text(format!("Hook Execution Details - {}", event.hook_type.display_name()))
                            .size(24),
                    ]
                    .spacing(20)
                )
                .padding(20),

                // Event metadata
                container(
                    column![
                        text(format!("🕐 Timestamp: {}", event.timestamp.format("%Y-%m-%d %H:%M:%S"))).size(14),
                        text(format!("🔧 Trigger: {}", event.trigger)).size(14),
                        text(format!("📊 Hooks Executed: {}", event.count)).size(14),
                        text(format!("📝 Session: {}", event.session_id.0)).size(12),
                    ]
                    .spacing(5)
                )
                .padding(20),

                // Log output section
                container(
                    column![
                        text("Hook Output:").size(18),
                        scrollable(
                            container(
                                text(log_output).size(12)
                            )
                            .padding(10)
                        )
                    ]
                    .spacing(10)
                )
                .padding(20),
            ]
            .spacing(0)
        )
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
    }

    /// Extract hook output from debug log file
    ///
    /// Searches for log lines around the hook execution timestamp
    /// and extracts relevant context including:
    /// - Hook trigger detection
    /// - Matched hooks count
    /// - Hook execution calls
    /// - Command output (if available)
    fn extract_hook_output(&self, log_path: &PathBuf, event: &HookEvent) -> Option<String> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let file = File::open(log_path).ok()?;
        let reader = BufReader::new(file);

        let mut output_lines = Vec::new();
        let mut found_relevant = false;

        let target_hook_type = event.hook_type.as_str();
        let target_trigger = &event.trigger;
        let timestamp_str = event.timestamp.format("%Y-%m-%d %H:%M:%S").to_string();

        // Extract lines around the event timestamp
        for line in reader.lines().flatten() {
            // Look for lines related to this hook type and trigger
            let is_relevant = line.contains(target_hook_type)
                || line.contains(target_trigger)
                || (found_relevant && (
                    line.contains("[DEBUG]")
                    || line.contains("[INFO]")
                    || line.contains("Running command:")
                    || line.contains("Hook output:")
                    || line.contains("Success")
                    || line.contains("Error")
                ));

            if is_relevant {
                found_relevant = true;
                output_lines.push(line.clone());

                // Stop after we've collected enough context (50 lines)
                if output_lines.len() > 50 {
                    break;
                }
            } else if found_relevant {
                // We've moved past the relevant section
                break;
            }
        }

        if output_lines.is_empty() {
            Some(format!(
                "No detailed output available for this hook execution.\n\n\
                Debug Log: {:?}\n\
                Hook Type: {}\n\
                Trigger: {}\n\
                Timestamp: {}\n\
                Hooks Executed: {}\n\n\
                💡 Tip: Enable DEBUG logging in Claude Code to see more details:\n\
                   Set RUST_LOG=debug in Claude Code's environment",
                log_path.file_name().unwrap_or_default(),
                event.hook_type.display_name(),
                event.trigger,
                timestamp_str,
                event.count
            ))
        } else {
            let header = format!(
                "📋 Hook Execution Log\n\
                ═══════════════════════════════════════\n\
                Hook Type: {}\n\
                Trigger: {}\n\
                Timestamp: {}\n\
                Hooks Executed: {}\n\
                Log File: {:?}\n\
                ═══════════════════════════════════════\n\n",
                event.hook_type.display_name(),
                event.trigger,
                timestamp_str,
                event.count,
                log_path.file_name().unwrap_or_default()
            );

            Some(format!("{}{}", header, output_lines.join("\n")))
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
                    button(text(format!(
                        "🔹 {} - {} triggered by {} ({} hooks)",
                        event.timestamp.format("%H:%M:%S"),
                        event.hook_type.display_name(),
                        event.trigger,
                        event.count
                    ))
                    .size(14))
                    .on_press(Message::EventClicked(event.clone()))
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

    /// Check if project-local hooks dispatcher is installed
    fn is_dispatcher_installed() -> bool {
        let home = match dirs::home_dir() {
            Some(h) => h,
            None => return false,
        };

        let dispatcher_path = home.join(".claude/hooks/project-hook-dispatcher.sh");
        let settings_path = home.join(".claude/settings.json");

        // Check if dispatcher script exists
        if !dispatcher_path.exists() {
            return false;
        }

        // Check if settings.json has the dispatcher hook
        if let Ok(contents) = std::fs::read_to_string(&settings_path) {
            contents.contains("project-hook-dispatcher.sh")
        } else {
            false
        }
    }

    /// Install project-local hooks dispatcher
    fn install_dispatcher() -> anyhow::Result<()> {
        use std::fs;
        use std::io::Write;

        let home = dirs::home_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine home directory"))?;

        let hooks_dir = home.join(".claude/hooks");
        let dispatcher_path = hooks_dir.join("project-hook-dispatcher.sh");
        let settings_path = home.join(".claude/settings.json");

        // Create hooks directory
        fs::create_dir_all(&hooks_dir)?;

        // Write dispatcher script
        let dispatcher_content = r#"#!/bin/bash
# Project-Local Hook Dispatcher
# Automatically installed by ClaudeHooker

HOOK_TYPE="${1:-session-start}"
PROJECT_HOOKS_DIR="$PWD/.claude/hooks"

# Check if project has local hooks directory
if [[ ! -d "$PROJECT_HOOKS_DIR" ]]; then
    exit 0
fi

# Look for hook file matching the type
HOOK_FILE="$PROJECT_HOOKS_DIR/${HOOK_TYPE}.sh"

if [[ -f "$HOOK_FILE" && -x "$HOOK_FILE" ]]; then
    echo "🔹 Running project-local hook: $HOOK_FILE"
    "$HOOK_FILE"
fi
"#;

        let mut file = fs::File::create(&dispatcher_path)?;
        file.write_all(dispatcher_content.as_bytes())?;

        // Make executable
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&dispatcher_path)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&dispatcher_path, perms)?;
        }

        // Update settings.json
        let settings_content = fs::read_to_string(&settings_path)?;
        let mut settings: serde_json::Value = serde_json::from_str(&settings_content)?;

        // Ensure hooks section exists
        if settings.get("hooks").is_none() {
            settings["hooks"] = serde_json::json!({});
        }

        // Install dispatcher for ALL hook types
        let hook_types = vec![
            ("SessionStart", "session-start"),
            ("UserPromptSubmit", "user-prompt-submit"),
            ("PreToolUse", "pre-tool-use"),
            ("PostToolUse", "post-tool-use"),
            ("Stop", "stop"),
            ("SubagentStop", "subagent-stop"),
        ];

        let mut any_installed = false;

        for (hook_type, script_arg) in hook_types {
            // Ensure hook type array exists
            if settings["hooks"].get(hook_type).is_none() {
                settings["hooks"][hook_type] = serde_json::json!([]);
            }

            // Check if dispatcher already exists for this hook type
            let dispatcher_cmd = format!("~/.claude/hooks/project-hook-dispatcher.sh {}", script_arg);

            let already_exists = settings["hooks"][hook_type]
                .as_array()
                .and_then(|arr| {
                    arr.iter().any(|matcher| {
                        matcher.get("hooks")
                            .and_then(|h| h.as_array())
                            .map(|hooks| {
                                hooks.iter().any(|hook| {
                                    hook.get("command")
                                        .and_then(|c| c.as_str())
                                        .map(|cmd| cmd == dispatcher_cmd)
                                        .unwrap_or(false)
                                })
                            })
                            .unwrap_or(false)
                    }).then_some(())
                })
                .is_some();

            if !already_exists {
                // Add dispatcher hook for this type
                let dispatcher_hook = serde_json::json!({
                    "matcher": "*",
                    "hooks": [{
                        "type": "command",
                        "command": dispatcher_cmd
                    }]
                });

                settings["hooks"][hook_type]
                    .as_array_mut()
                    .unwrap()
                    .push(dispatcher_hook);

                any_installed = true;
                tracing::info!("Added {} dispatcher", hook_type);
            }
        }

        // Write updated settings if any changes were made
        if any_installed {
            let backup_path = settings_path.with_extension("json.backup");
            fs::copy(&settings_path, &backup_path)?;

            let updated_content = serde_json::to_string_pretty(&settings)?;
            fs::write(&settings_path, updated_content)?;

            tracing::info!("Settings updated with project hook dispatchers");
        }

        Ok(())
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

/// Subscription for terminal detection
fn terminal_detection() -> Subscription<Message> {
    use iced::subscription;

    struct TerminalState {
        last_context: Option<(String, Option<PathBuf>)>,
    }

    subscription::unfold(
        std::any::TypeId::of::<TerminalState>(),
        TerminalState { last_context: None },
        |mut state| async move {
            // Poll for terminal changes every 2 seconds
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

            // Detect active terminal
            let terminal_ctx = TerminalDetector::detect_active_terminal();

            // Check if terminal context changed (app name OR working directory)
            let current_context = terminal_ctx.as_ref()
                .map(|t| (t.app_name.clone(), t.working_directory.clone()));
            let changed = current_context != state.last_context;

            if changed {
                state.last_context = current_context;
                (Message::TerminalChanged(terminal_ctx), state)
            } else {
                (Message::Tick, state)
            }
        },
    )
}
