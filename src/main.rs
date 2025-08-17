mod api;
mod app;
mod clipboard;
mod config;
mod hotkey;
mod tray;
mod validation;

use anyhow::Result;
use tracing_subscriber;

fn main() -> Result<()> {
    // Initialize GTK for system tray support
    gtk::init().ok();
    
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("prompt_improver=debug".parse()?)
        )
        .init();

    // Load configuration
    let config = config::Config::load()?;

    // Run the application using iced::application
    iced::application(
        app::PromptImprover::title,
        app::PromptImprover::update, 
        app::PromptImprover::view,
    )
    .subscription(app::PromptImprover::subscription)
    .theme(app::PromptImprover::theme)
    .window(iced::window::Settings {
        size: iced::Size::new(900.0, 600.0),
        position: iced::window::Position::Centered,
        transparent: false,
        decorations: true,
        icon: None,
        ..Default::default()
    })
    .run_with(|| app::PromptImprover::new(config))?;

    Ok(())
}