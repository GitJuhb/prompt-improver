mod api;
mod config;
mod validation;
mod headless;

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
    
    if config.api_key.is_empty() {
        eprintln!("❌ Error: No API key found!");
        eprintln!("Please set ANTHROPIC_API_KEY environment variable or create .env file");
        std::process::exit(1);
    }

    // Create and run the headless daemon
    let mut daemon = headless::HeadlessDaemon::new(config)?;
    daemon.run().await?;

    Ok(())
}