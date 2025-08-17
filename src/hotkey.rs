use anyhow::Result;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{HotKey, Code, Modifiers},
};
use std::sync::mpsc;
use std::str::FromStr;

pub enum HotkeyMessage {
    Triggered,
}

pub struct HotkeyManager {
    _manager: GlobalHotKeyManager,
    rx: mpsc::Receiver<HotkeyMessage>,
    _hotkey: HotKey,
}

impl HotkeyManager {
    pub fn new(hotkey_str: &str) -> Result<Self> {
        let manager = GlobalHotKeyManager::new()?;
        let (tx, rx) = mpsc::channel();
        
        // Parse hotkey string (e.g., "ctrl+shift+i")
        let hotkey = Self::parse_hotkey(hotkey_str)?;
        
        // Register the hotkey
        manager.register(hotkey)?;
        
        // Listen for hotkey events in a separate thread
        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            loop {
                if let Ok(event) = receiver.recv() {
                    if event.state == HotKeyState::Pressed {
                        tx.send(HotkeyMessage::Triggered).ok();
                    }
                }
            }
        });
        
        Ok(Self {
            _manager: manager,
            rx,
            _hotkey: hotkey,
        })
    }
    
    fn parse_hotkey(hotkey_str: &str) -> Result<HotKey> {
        let parts: Vec<&str> = hotkey_str.split('+').collect();
        let mut modifiers = Modifiers::empty();
        let mut code = None;
        
        for part in parts {
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
                "shift" => modifiers |= Modifiers::SHIFT,
                "alt" => modifiers |= Modifiers::ALT,
                "super" | "meta" | "cmd" => modifiers |= Modifiers::SUPER,
                key => {
                    // Parse the key code
                    code = Some(match key {
                        "a" => Code::KeyA,
                        "b" => Code::KeyB,
                        "c" => Code::KeyC,
                        "d" => Code::KeyD,
                        "e" => Code::KeyE,
                        "f" => Code::KeyF,
                        "g" => Code::KeyG,
                        "h" => Code::KeyH,
                        "i" => Code::KeyI,
                        "j" => Code::KeyJ,
                        "k" => Code::KeyK,
                        "l" => Code::KeyL,
                        "m" => Code::KeyM,
                        "n" => Code::KeyN,
                        "o" => Code::KeyO,
                        "p" => Code::KeyP,
                        "q" => Code::KeyQ,
                        "r" => Code::KeyR,
                        "s" => Code::KeyS,
                        "t" => Code::KeyT,
                        "u" => Code::KeyU,
                        "v" => Code::KeyV,
                        "w" => Code::KeyW,
                        "x" => Code::KeyX,
                        "y" => Code::KeyY,
                        "z" => Code::KeyZ,
                        "space" => Code::Space,
                        "enter" | "return" => Code::Enter,
                        "tab" => Code::Tab,
                        "escape" | "esc" => Code::Escape,
                        "f1" => Code::F1,
                        "f2" => Code::F2,
                        "f3" => Code::F3,
                        "f4" => Code::F4,
                        "f5" => Code::F5,
                        "f6" => Code::F6,
                        "f7" => Code::F7,
                        "f8" => Code::F8,
                        "f9" => Code::F9,
                        "f10" => Code::F10,
                        "f11" => Code::F11,
                        "f12" => Code::F12,
                        _ => return Err(anyhow::anyhow!("Unknown key: {}", key)),
                    });
                }
            }
        }
        
        let code = code.ok_or_else(|| anyhow::anyhow!("No key specified in hotkey"))?;
        
        Ok(HotKey::new(Some(modifiers), code))
    }
    
    pub fn try_recv(&self) -> Option<HotkeyMessage> {
        self.rx.try_recv().ok()
    }
}