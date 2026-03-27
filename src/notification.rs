use notify_rust::Notification;

pub trait Notifier {
    fn send(&self, title: &str, message: &str) -> Result<(), String>;
}

pub struct DesktopNotifier;
impl Notifier for DesktopNotifier {
    fn send(&self, title: &str, message: &str) -> Result<(), String> {
        Notification::new()
            .summary(title)
            .body(message)
            .appname("R2O")
            .icon("rust")
            .timeout(5000)
            .show()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
