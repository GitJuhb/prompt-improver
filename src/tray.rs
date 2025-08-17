use anyhow::Result;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    TrayIcon, TrayIconBuilder,
};
use std::sync::mpsc;
extern crate gtk;

pub enum TrayMessage {
    ShowWindow,
    ImproveClipboard,
    OpenSettings,
    Quit,
}

pub struct SystemTray {
    #[allow(dead_code)]
    tray: TrayIcon,
    rx: mpsc::Receiver<TrayMessage>,
}

impl SystemTray {
    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        
        // Create menu items
        let show_item = MenuItem::new("Show Window", true, None);
        let improve_item = MenuItem::new("Improve Clipboard", true, None);
        let settings_item = MenuItem::new("Settings", true, None);
        let separator = PredefinedMenuItem::separator();
        let quit_item = MenuItem::new("Quit", true, None);
        
        // Build menu
        let menu = Menu::new();
        menu.append(&show_item)?;
        menu.append(&improve_item)?;
        menu.append(&settings_item)?;
        menu.append(&separator)?;
        menu.append(&quit_item)?;
        
        // Create tray icon
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Prompt Improver - Click to show")
            .build()?;
        
        // Store item IDs for comparison
        let show_id = show_item.id().0.clone();
        let improve_id = improve_item.id().0.clone();
        let settings_id = settings_item.id().0.clone();
        let quit_id = quit_item.id().0.clone();
        
        // Handle menu events in a separate thread
        let tx_clone = tx.clone();
        std::thread::spawn(move || {
            let menu_channel = MenuEvent::receiver();
            loop {
                if let Ok(event) = menu_channel.recv() {
                    let msg = if event.id.0 == show_id {
                        Some(TrayMessage::ShowWindow)
                    } else if event.id.0 == improve_id {
                        Some(TrayMessage::ImproveClipboard)
                    } else if event.id.0 == settings_id {
                        Some(TrayMessage::OpenSettings)
                    } else if event.id.0 == quit_id {
                        Some(TrayMessage::Quit)
                    } else {
                        None
                    };
                    
                    if let Some(msg) = msg {
                        tx_clone.send(msg).ok();
                    }
                }
            }
        });
        
        Ok(Self { tray, rx })
    }
    
    pub fn try_recv(&self) -> Option<TrayMessage> {
        self.rx.try_recv().ok()
    }
}