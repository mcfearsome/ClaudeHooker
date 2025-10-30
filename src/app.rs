use crate::hooks::{HookRegistry, HookType};
use iced::{widget::{column, container, text, scrollable, row}, Application, Command, Element, Theme};

/// Main application state
pub struct ClaudeHookerApp {
    hook_registry: HookRegistry,
    loading: bool,
    error: Option<String>,
}

/// Messages that can be sent to update the application
#[derive(Debug, Clone)]
pub enum Message {
    HooksLoaded(Result<HookRegistry, String>),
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
            loading: true,
            error: None,
        };

        // Load hooks asynchronously
        let load_command = Command::perform(
            async {
                crate::hooks::parser::load_hooks()
                    .map_err(|e| e.to_string())
            },
            Message::HooksLoaded,
        );

        (app, load_command)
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
                        tracing::info!(
                            "Loaded {} hooks ({} enabled)",
                            registry.total_count(),
                            registry.enabled_count()
                        );
                        self.hook_registry = registry;
                        self.error = None;
                    }
                    Err(e) => {
                        tracing::error!("Failed to load hooks: {}", e);
                        self.error = Some(e);
                    }
                }
            }
        }

        Command::none()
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

        // Main UI: Display hooks by type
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

                    text(format!("  {} → {}", hook.matcher, name))
                        .size(14)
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
