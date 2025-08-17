mod api;
mod config;
mod clipboard_trigger;

use anyhow::Result;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("prompt_improver=info".parse()?)
        )
        .init();

    // Load configuration
    let config = config::Config::load()?;
    
    println!("🔑 API key starts with: {}", 
        if config.api_key.len() > 15 {
            &config.api_key[..15]
        } else {
            "too short"
        }
    );
    
    if config.api_key.is_empty() {
        eprintln!("❌ Error: No API key found!");
        eprintln!("Please set ANTHROPIC_API_KEY environment variable or create .env file");
        std::process::exit(1);
    }

    // Create and run the clipboard trigger daemon
    let mut daemon = clipboard_trigger::ClipboardTriggerDaemon::new(config)?;
    daemon.run().await?;

    Ok(())
}