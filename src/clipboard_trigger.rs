use anyhow::Result;
use arboard::Clipboard;
use std::time::Duration;
use crate::{
    api::AnthropicClient,
    config::Config,
};

pub struct ClipboardTriggerDaemon {
    clipboard: Clipboard,
    api_client: AnthropicClient,
    last_content: String,
    trigger: String,
}

impl ClipboardTriggerDaemon {
    pub fn new(config: Config) -> Result<Self> {
        let clipboard = Clipboard::new()?;
        let api_client = AnthropicClient::new(config)?;
        
        Ok(Self {
            clipboard,
            api_client,
            last_content: String::new(),
            trigger: ";;;".to_string(), // Triple semicolon triggers improvement
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        println!("🚀 Prompt Improver - Clipboard Trigger Mode");
        println!("📋 Add ';;;' at the end of any text to improve it");
        println!("✨ Using Claude Opus 4.1");
        println!("🔄 Monitoring clipboard...\n");

        // Show startup notification
        Self::notify("Prompt Improver Ready", "Add ;;; to text to trigger improvement")?;

        loop {
            // Check clipboard
            if let Ok(current) = self.clipboard.get_text() {
                // Check if content changed and ends with trigger
                if current != self.last_content && current.ends_with(&self.trigger) {
                    // Remove trigger and sanitize text
                    let text = current.trim_end_matches(&self.trigger).trim()
                        .replace('\r', " ")
                        .replace('\n', " ")
                        .replace('\t', " ");
                    
                    if !text.is_empty() {
                        println!("📝 Detected text to improve: {}", 
                            if text.len() > 50 {
                                format!("{}...", &text[..50])
                            } else {
                                text.to_string()
                            }
                        );
                        
                        // Show processing notification
                        Self::notify("🔄 Improving Prompt", "Sending to Claude Opus 4.1...")?;
                        
                        // Improve the prompt
                        println!("🔗 Sending to Claude API: '{}'", text);
                        match self.api_client.improve_prompt(&text).await {
                            Ok(improved) => {
                                // Replace clipboard
                                self.clipboard.set_text(&improved.improved)?;
                                self.last_content = improved.improved.clone();
                                
                                let tokens = improved.input_tokens + improved.output_tokens;
                                println!("✅ Improved! Used {} tokens\n", tokens);
                                
                                Self::notify(
                                    "✨ Prompt Improved!",
                                    &format!("Used {} tokens", tokens)
                                )?;
                            }
                            Err(e) => {
                                println!("❌ Full error: {:?}\n", e);
                                println!("❌ Error display: {}\n", e);
                                Self::notify("❌ API Error", &format!("Check console: {}", e))?;
                                
                                // Keep original without trigger
                                self.clipboard.set_text(&text)?;
                                self.last_content = text.clone();
                            }
                        }
                    }
                } else {
                    self.last_content = current;
                }
            }
            
            // Check every 200ms
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    fn notify(title: &str, message: &str) -> Result<()> {
        std::process::Command::new("notify-send")
            .arg(title)
            .arg(message)
            .arg("--icon=dialog-information")
            .arg("--app-name=Prompt Improver")
            .spawn()?;
        Ok(())
    }
}