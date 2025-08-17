use anyhow::Result;
use arboard::Clipboard;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::Duration;

pub struct ClipboardMonitor {
    clipboard: Arc<Mutex<Clipboard>>,
    last_content: Arc<Mutex<String>>,
}

impl ClipboardMonitor {
    pub fn new() -> Result<Self> {
        let clipboard = Clipboard::new()?;
        Ok(Self {
            clipboard: Arc::new(Mutex::new(clipboard)),
            last_content: Arc::new(Mutex::new(String::new())),
        })
    }

    pub async fn get_text(&self) -> Result<String> {
        let mut clipboard = self.clipboard.lock().await;
        let text = clipboard.get_text()?;
        Ok(text)
    }

    pub async fn set_text(&self, text: &str) -> Result<()> {
        let mut clipboard = self.clipboard.lock().await;
        clipboard.set_text(text)?;
        
        // Update last content to avoid re-processing
        let mut last = self.last_content.lock().await;
        *last = text.to_string();
        
        Ok(())
    }

    pub async fn has_new_content(&self) -> Result<bool> {
        let current = self.get_text().await?;
        let last = self.last_content.lock().await;
        
        if current != *last && !current.is_empty() {
            drop(last);
            let mut last = self.last_content.lock().await;
            *last = current;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn start_monitoring<F>(&self, mut callback: F) 
    where
        F: FnMut(String) + Send + 'static,
    {
        let clipboard = self.clipboard.clone();
        let last_content = self.last_content.clone();
        
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(500)).await;
                
                if let Ok(mut cb) = clipboard.try_lock() {
                    if let Ok(current) = cb.get_text() {
                        let mut last = last_content.lock().await;
                        
                        if current != *last && !current.is_empty() {
                            *last = current.clone();
                            callback(current);
                        }
                    }
                }
            }
        });
    }
}