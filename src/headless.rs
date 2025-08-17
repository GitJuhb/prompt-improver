use anyhow::Result;
use arboard::Clipboard;
use global_hotkey::{GlobalHotKeyManager, GlobalHotKeyEvent};
use global_hotkey::hotkey::{HotKey, Code, Modifiers};
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::{
    api::AnthropicClient,
    config::Config,
};

pub struct HeadlessDaemon {
    clipboard: Arc<Mutex<Clipboard>>,
    api_client: AnthropicClient,
    hotkey_manager: GlobalHotKeyManager,
    hotkey: HotKey,
}

impl HeadlessDaemon {
    pub fn new(config: Config) -> Result<Self> {
        let clipboard = Arc::new(Mutex::new(Clipboard::new()?));
        let api_client = AnthropicClient::new(config.clone())?;
        
        // Create hotkey manager
        let hotkey_manager = GlobalHotKeyManager::new()?;
        
        // Register Ctrl+Shift+I as the hotkey
        let hotkey = HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyI,
        );
        
        hotkey_manager.register(hotkey)?;
        println!("✅ Hotkey registered: Ctrl+Shift+I (ID: {:?})", hotkey.id());
        
        Ok(Self {
            clipboard,
            api_client,
            hotkey_manager,
            hotkey,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        println!("🚀 Prompt Improver Daemon Started (Headless Mode)");
        println!("⌨️  Press Ctrl+Shift+I to improve clipboard content");
        println!("✨ Using Claude Sonnet 4");
        println!("🔔 Toast notifications enabled");
        println!("👂 Listening for hotkey...\n");

        // Show startup notification
        Self::notify("Prompt Improver Ready", "Press Ctrl+Shift+I to improve clipboard text")?;

        // Create receiver for hotkey events
        let receiver = GlobalHotKeyEvent::receiver();

        let mut event_count = 0;
        loop {
            // Check for hotkey events
            if let Ok(event) = receiver.try_recv() {
                event_count += 1;
                println!("🔑 Hotkey event #{}: ID={:?}, State={:?}", event_count, event.id, event.state);
                
                if event.id == self.hotkey.id() && event.state == global_hotkey::HotKeyState::Pressed {
                    println!("✨ Hotkey triggered! Processing clipboard...");
                    // Process clipboard
                    self.process_clipboard().await?;
                }
            }
            
            // Small delay to prevent excessive CPU usage
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    }

    async fn process_clipboard(&self) -> Result<()> {
        let mut clipboard = self.clipboard.lock().await;
        
        // Get current clipboard content
        let original_text = match clipboard.get_text() {
            Ok(text) if !text.trim().is_empty() => text,
            Ok(_) => {
                Self::notify("⚠️ Empty Clipboard", "Copy some text first, then press the hotkey")?;
                return Ok(());
            }
            Err(e) => {
                Self::notify("❌ Clipboard Error", &format!("Could not read clipboard: {}", e))?;
                return Err(e.into());
            }
        };
        
        drop(clipboard); // Release lock while processing
        
        println!("📝 Processing: {}", 
            if original_text.len() > 50 {
                format!("{}...", &original_text[..50])
            } else {
                original_text.clone()
            }
        );
        
        // Show processing notification
        Self::notify("🔄 Improving Prompt", "Sending to Claude Sonnet 4...")?;
        
        // Improve the prompt
        match self.api_client.improve_prompt(&original_text).await {
            Ok(improved) => {
                // Update clipboard with improved text
                let mut clipboard = self.clipboard.lock().await;
                clipboard.set_text(&improved.improved)?;
                
                let token_info = format!(
                    "✅ Success! Used {} tokens", 
                    improved.input_tokens + improved.output_tokens
                );
                
                println!("✅ Improved and copied to clipboard!");
                println!("📊 Tokens - Input: {} | Output: {} | Total: {}\n", 
                    improved.input_tokens, 
                    improved.output_tokens,
                    improved.input_tokens + improved.output_tokens
                );
                
                // Show success notification
                Self::notify("✨ Prompt Improved!", &token_info)?;
            }
            Err(e) => {
                let error_msg = format!("Error: {}", e);
                println!("❌ {}\n", error_msg);
                Self::notify("❌ Improvement Failed", &error_msg)?;
            }
        }
        
        Ok(())
    }

    fn notify(title: &str, message: &str) -> Result<()> {
        // Use notify-send for Linux/NixOS notifications
        std::process::Command::new("notify-send")
            .arg(title)
            .arg(message)
            .arg("--icon=dialog-information")
            .arg("--app-name=Prompt Improver")
            .spawn()?;
        Ok(())
    }
}