use std::io::Write;
use std::process::{Command, Stdio};

pub trait ClipboardBackend {
    fn copy(&self, text: &str) -> Result<(), String>;
}

pub struct WaylandBackend;
impl ClipboardBackend for WaylandBackend {
    fn copy(&self, text: &str) -> Result<(), String> {
        let mut child = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|_| "wl-copy not found".to_string())?;

        child
            .stdin
            .as_mut()
            .ok_or("Failed to open stdin")?
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}

pub struct X11Backend;
impl ClipboardBackend for X11Backend {
    fn copy(&self, text: &str) -> Result<(), String> {
        let mut child = Command::new("xclip")
            .args(["-selection", "clipboard"])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|_| "xclip not found".to_string())?;

        child
            .stdin
            .as_mut()
            .ok_or("Failed to open stdin")?
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())?;

        Ok(())
    }
}

pub fn get_clipboard_backend() -> Box<dyn ClipboardBackend> {
    if std::env::var("WAYLAND_DISPLAY").is_ok() {
        Box::new(WaylandBackend)
    } else {
        Box::new(X11Backend)
    }
}
