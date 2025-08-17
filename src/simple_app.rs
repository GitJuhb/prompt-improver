use iced::{
    widget::{button, column, container, row, text, text_editor, Container},
    Alignment, Element, Length, Task, Theme,
};
use crate::{
    api::{AnthropicClient, ImprovedPrompt}, 
    clipboard::ClipboardMonitor, 
    config::Config,
};
use std::sync::Arc;

pub struct SimplePromptImprover {
    config: Config,
    original_text: text_editor::Content,
    improved_text: text_editor::Content,
    status: Status,
    api_client: Option<AnthropicClient>,
    clipboard_monitor: Option<Arc<ClipboardMonitor>>,
    token_usage: TokenUsage,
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
    LoadFromClipboard,
    ClipboardLoaded(String),
    ClipboardSet,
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

impl SimplePromptImprover {
    pub fn new(flags: Config) -> (Self, Task<Message>) {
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
            },
            Task::none(),
        )
    }

    pub fn title(&self) -> String {
        String::from("Prompt Improver - Simple Mode")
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
                    
                    if text.trim().is_empty() {
                        self.status = Status::Error("Please enter some text to improve".to_string());
                        return Task::none();
                    }
                    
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
                    self.status = Status::Success;
                    Task::perform(
                        async move {
                            monitor.set_text(&text).await.ok();
                        },
                        |_| Message::ClipboardSet,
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
                        |_| Message::ClipboardSet,
                    )
                } else {
                    Task::none()
                }
            }
            Message::TryAgain => {
                self.update(Message::ImprovePrompt)
            }
            Message::LoadFromClipboard => {
                if let Some(monitor) = &self.clipboard_monitor {
                    let monitor = monitor.clone();
                    Task::perform(
                        async move {
                            monitor.get_text().await.unwrap_or_default()
                        },
                        Message::ClipboardLoaded,
                    )
                } else {
                    Task::none()
                }
            }
            Message::ClipboardLoaded(text) => {
                self.original_text = text_editor::Content::with_text(&text);
                Task::none()
            }
            Message::ClipboardSet => {
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let original_editor = text_editor(&self.original_text)
            .on_action(Message::OriginalTextChanged)
            .height(Length::Fill)
            .padding(10)
            .placeholder("Paste or type your prompt here...");

        let improved_editor = text_editor(&self.improved_text)
            .on_action(Message::ImprovedTextChanged)
            .height(Length::Fill)
            .padding(10)
            .placeholder("Improved prompt will appear here...");

        let status_text = match &self.status {
            Status::Idle => "Ready to improve your prompt",
            Status::Processing => "🔄 Improving prompt...",
            Status::Success => "✅ Prompt improved successfully!",
            Status::Error(e) => e,
        };

        let status_color = match &self.status {
            Status::Success => [0.0, 0.8, 0.0],
            Status::Error(_) => [0.8, 0.0, 0.0],
            Status::Processing => [0.0, 0.5, 0.8],
            _ => [0.5, 0.5, 0.5],
        };

        let improve_button = button("🚀 Improve Prompt")
            .on_press(Message::ImprovePrompt)
            .padding(10);

        let copy_improved_button = button("📋 Copy Improved")
            .on_press(Message::CopyImproved)
            .padding(10);

        let load_clipboard_button = button("📥 Load from Clipboard")
            .on_press(Message::LoadFromClipboard)
            .padding(10);

        let try_again_button = button("🔄 Try Again")
            .on_press(Message::TryAgain)
            .padding(10);

        let token_info = if self.token_usage.total > 0 {
            text(format!(
                "📊 Tokens - Input: {} | Output: {} | Total: {}",
                self.token_usage.input,
                self.token_usage.output,
                self.token_usage.total
            ))
            .size(12)
        } else {
            text("").size(12)
        };

        let controls = row![
            load_clipboard_button,
            improve_button,
            copy_improved_button,
            try_again_button,
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let original_column = column![
            text("📝 Original Prompt").size(18),
            Container::new(original_editor)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_theme| container::Style {
                    border: iced::Border {
                        color: [0.3, 0.3, 0.3].into(),
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    ..Default::default()
                }),
        ]
        .spacing(10)
        .width(Length::Fill);

        let improved_column = column![
            text("✨ Improved Prompt (Claude Sonnet 4)").size(18),
            Container::new(improved_editor)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_theme| container::Style {
                    border: iced::Border {
                        color: [0.3, 0.3, 0.3].into(),
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    ..Default::default()
                }),
        ]
        .spacing(10)
        .width(Length::Fill);

        let editors = row![
            original_column,
            improved_column,
        ]
        .spacing(20)
        .height(Length::Fill);

        let status_bar = container(column![
            text(status_text)
                .size(14)
                .color(status_color),
            token_info,
            controls,
        ].spacing(10))
        .padding(20)
        .style(|_theme| container::Style {
            background: Some(iced::Color::from_rgba(0.1, 0.1, 0.1, 0.9).into()),
            border: iced::Border {
                color: [0.2, 0.2, 0.2].into(),
                width: 1.0,
                radius: 5.0.into(),
            },
            ..Default::default()
        });

        let content = column![
            text("🤖 Prompt Improver")
                .size(24)
                .color([0.8, 0.8, 1.0]),
            text("Powered by Claude Sonnet 4")
                .size(12)
                .color([0.6, 0.6, 0.8]),
            editors,
            status_bar,
        ]
        .spacing(10);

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