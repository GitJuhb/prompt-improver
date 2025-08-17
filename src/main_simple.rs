mod api;
mod simple_app;
mod clipboard;
mod config;
mod validation;

use anyhow::Result;
use tracing_subscriber;

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("prompt_improver=info".parse()?)
        )
        .init();

    println!("🚀 Starting Prompt Improver (Simple Mode)...");

    // Load configuration
    let config = config::Config::load()?;

    // Run the application using iced::application
    iced::application(
        simple_app::SimplePromptImprover::title,
        simple_app::SimplePromptImprover::update, 
        simple_app::SimplePromptImprover::view,
    )
    .subscription(simple_app::SimplePromptImprover::subscription)
    .theme(simple_app::SimplePromptImprover::theme)
    .window(iced::window::Settings {
        size: iced::Size::new(1200.0, 700.0),
        position: iced::window::Position::Centered,
        transparent: false,
        decorations: true,
        icon: None,
        ..Default::default()
    })
    .run_with(|| simple_app::SimplePromptImprover::new(config))?;

    Ok(())
}