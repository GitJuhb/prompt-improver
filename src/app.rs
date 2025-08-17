use iced::{
    widget::{button, column, container, row, text, text_editor, Container},
    Alignment, Element, Length, Task, Theme,
};
use crate::{
    api::{AnthropicClient, ImprovedPrompt}, 
    clipboard::ClipboardMonitor, 
    config::Config,
    hotkey::{HotkeyManager, HotkeyMessage},
    tray::{SystemTray, TrayMessage},
};
use std::sync::Arc;

pub struct PromptImprover {
    config: Config,
    original_text: text_editor::Content,
    improved_text: text_editor::Content,
    status: Status,
    api_client: Option<AnthropicClient>,
    clipboard_monitor: Option<Arc<ClipboardMonitor>>,
    token_usage: TokenUsage,
    system_tray: Option<SystemTray>,
    hotkey_manager: Option<HotkeyManager>,
    window_visible: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    OriginalTextChanged(text_editor::Action),
    ImprovedTextChanged(text_editor::Action),
    ImprovePrompt,
    CopyImproved,
    CopyOriginal,
    TryAgain,
    ApiResponse(Result<ImprovedPrompt, String>),
    ClipboardChanged(String),
    ToggleAutoMode,
    OpenSettings,
    CheckTray,
    CheckHotkey,
    ShowWindow,
    HideWindow,
    Quit,
}

#[derive(Debug, Clone)]
enum Status {
    Idle,
    Processing,
    Success,
    Error(String),
}

#[derive(Debug, Default, Clone)]
struct TokenUsage {
    input: u32,
    output: u32,
    total: u32,
}

impl PromptImprover {
    pub fn new_simple(flags: Config) -> (Self, Task<Message>) {
        let api_client = if !flags.api_key.is_empty() {
            AnthropicClient::new(flags.clone()).ok()
        } else {
            None
        };

        let clipboard_monitor = ClipboardMonitor::new().ok().map(Arc::new);

        (
            Self {
                config: flags,
                original_text: text_editor::Content::new(),
                improved_text: text_editor::Content::new(),
                status: Status::Idle,
                api_client,
                clipboard_monitor,
                token_usage: TokenUsage::default(),
                system_tray: None,
                hotkey_manager: None,
                window_visible: true,
            },
            Task::none(),
        )
    }
    
    pub fn new(flags: Config) -> (Self, Task<Message>) {
        let api_client = if !flags.api_key.is_empty() {
            AnthropicClient::new(flags.clone()).ok()
        } else {
            None
        };

        let clipboard_monitor = ClipboardMonitor::new().ok().map(Arc::new);
        // Disable system tray for now - GTK initialization issues
        let system_tray = None; // SystemTray::new().ok();
        let hotkey_manager = HotkeyManager::new(&flags.hotkey).ok();

        let tasks = vec![
            // Task::perform(async {}, |_| Message::CheckTray),
            Task::perform(async {}, |_| Message::CheckHotkey),
        ];

        (
            Self {
                config: flags,
                original_text: text_editor::Content::new(),
                improved_text: text_editor::Content::new(),
                status: Status::Idle,
                api_client,
                clipboard_monitor,
                token_usage: TokenUsage::default(),
                system_tray,
                hotkey_manager,
                window_visible: true,
            },
            Task::batch(tasks),
        )
    }

    pub fn title(&self) -> String {
        String::from("Prompt Improver")
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OriginalTextChanged(action) => {
                self.original_text.perform(action);
                Task::none()
            }
            Message::ImprovedTextChanged(action) => {
                self.improved_text.perform(action);
                Task::none()
            }
            Message::ImprovePrompt => {
                if let Some(client) = &self.api_client {
                    self.status = Status::Processing;
                    let text = self.original_text.text();
                    let client = client.clone();
                    
                    Task::perform(
                        async move {
                            match client.improve_prompt(&text).await {
                                Ok(improved) => Ok(improved),
                                Err(e) => Err(e.to_string()),
                            }
                        },
                        Message::ApiResponse,
                    )
                } else {
                    self.status = Status::Error("API client not configured".to_string());
                    Task::none()
                }
            }
            Message::ApiResponse(result) => {
                match result {
                    Ok(improved) => {
                        self.improved_text = text_editor::Content::with_text(&improved.improved);
                        self.token_usage = TokenUsage {
                            input: improved.input_tokens,
                            output: improved.output_tokens,
                            total: improved.input_tokens + improved.output_tokens,
                        };
                        self.status = Status::Success;
                    }
                    Err(error) => {
                        self.status = Status::Error(error);
                    }
                }
                Task::none()
            }
            Message::CopyImproved => {
                if let Some(monitor) = &self.clipboard_monitor {
                    let text = self.improved_text.text();
                    let monitor = monitor.clone();
                    Task::perform(
                        async move {
                            monitor.set_text(&text).await.ok();
                        },
                        |_| Message::CopyImproved,
                    )
                } else {
                    Task::none()
                }
            }
            Message::CopyOriginal => {
                if let Some(monitor) = &self.clipboard_monitor {
                    let text = self.original_text.text();
                    let monitor = monitor.clone();
                    Task::perform(
                        async move {
                            monitor.set_text(&text).await.ok();
                        },
                        |_| Message::CopyOriginal,
                    )
                } else {
                    Task::none()
                }
            }
            Message::TryAgain => {
                self.update(Message::ImprovePrompt)
            }
            Message::ClipboardChanged(text) => {
                self.original_text = text_editor::Content::with_text(&text);
                if self.config.auto_copy {
                    self.update(Message::ImprovePrompt)
                } else {
                    Task::none()
                }
            }
            Message::ToggleAutoMode => {
                self.config.auto_copy = !self.config.auto_copy;
                Task::none()
            }
            Message::OpenSettings => {
                // TODO: Open settings window
                Task::none()
            }
            Message::CheckTray => {
                // Check for tray messages
                if let Some(tray) = &self.system_tray {
                    if let Some(msg) = tray.try_recv() {
                        match msg {
                            TrayMessage::ShowWindow => {
                                return self.update(Message::ShowWindow);
                            }
                            TrayMessage::ImproveClipboard => {
                                // Get clipboard and improve
                                if let Some(monitor) = &self.clipboard_monitor {
                                    let monitor = monitor.clone();
                                    return Task::batch(vec![
                                        Task::perform(
                                            async move {
                                                monitor.get_text().await.unwrap_or_default()
                                            },
                                            Message::ClipboardChanged,
                                        ),
                                        Task::perform(async {}, |_| Message::CheckTray),
                                    ]);
                                }
                            }
                            TrayMessage::OpenSettings => {
                                return self.update(Message::OpenSettings);
                            }
                            TrayMessage::Quit => {
                                return self.update(Message::Quit);
                            }
                        }
                    }
                }
                // Schedule next check
                Task::perform(
                    async {
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    },
                    |_| Message::CheckTray,
                )
            }
            Message::CheckHotkey => {
                // Check for hotkey events
                if let Some(hotkey) = &self.hotkey_manager {
                    if let Some(HotkeyMessage::Triggered) = hotkey.try_recv() {
                        // Get clipboard and improve
                        if let Some(monitor) = &self.clipboard_monitor {
                            let monitor = monitor.clone();
                            return Task::batch(vec![
                                Task::perform(
                                    async move {
                                        monitor.get_text().await.unwrap_or_default()
                                    },
                                    Message::ClipboardChanged,
                                ),
                                Task::perform(async {}, |_| Message::ShowWindow),
                                Task::perform(async {}, |_| Message::CheckHotkey),
                            ]);
                        }
                    }
                }
                // Schedule next check
                Task::perform(
                    async {
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    },
                    |_| Message::CheckHotkey,
                )
            }
            Message::ShowWindow => {
                self.window_visible = true;
                Task::perform(async {}, |_| Message::ShowWindow)
            }
            Message::HideWindow => {
                self.window_visible = false;
                Task::perform(async {}, |_| Message::HideWindow)
            }
            Message::Quit => {
                std::process::exit(0);
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let original_editor = text_editor(&self.original_text)
            .on_action(Message::OriginalTextChanged)
            .height(Length::Fill)
            .padding(10);

        let improved_editor = text_editor(&self.improved_text)
            .on_action(Message::ImprovedTextChanged)
            .height(Length::Fill)
            .padding(10);

        let status_text = match &self.status {
            Status::Idle => "Ready to improve your prompt",
            Status::Processing => "Improving prompt...",
            Status::Success => "Prompt improved successfully!",
            Status::Error(e) => e,
        };

        let improve_button = button("Improve Prompt")
            .on_press(Message::ImprovePrompt)
            .padding(10);

        let copy_improved_button = button("Copy Improved")
            .on_press(Message::CopyImproved)
            .padding(10);

        let try_again_button = button("Try Again")
            .on_press(Message::TryAgain)
            .padding(10);

        let token_info = text(format!(
            "Tokens - Input: {} | Output: {} | Total: {}",
            self.token_usage.input,
            self.token_usage.output,
            self.token_usage.total
        ))
        .size(12);

        let controls = row![
            improve_button,
            copy_improved_button,
            try_again_button,
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let original_column = column![
            text("Original Prompt").size(16),
            Container::new(original_editor)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .spacing(10)
        .width(Length::Fill);

        let improved_column = column![
            text("Improved Prompt").size(16),
            Container::new(improved_editor)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .spacing(10)
        .width(Length::Fill);

        let content = column![
            row![
                original_column,
                improved_column,
            ]
            .spacing(20)
            .height(Length::Fill),
            container(column![
                text(status_text).size(14),
                token_info,
                controls,
            ].spacing(10))
            .padding(20),
        ];

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .into()
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::none()
    }
}