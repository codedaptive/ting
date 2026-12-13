mod email;
mod sms;

pub use email::Email;
pub use sms::Sms;

pub trait Channel {
    fn name(&self) -> &str;

    fn send(&self, recipient: &str, text: &str) -> Result<(), String>;

    fn format(&self, subject: &str, body: &str) -> String {
        format!("{subject}: {body}")
    }
}

pub struct Console;

impl Channel for Console {
    fn name(&self) -> &str {
        "console"
    }

    fn send(&self, recipient: &str, text: &str) -> Result<(), String> {
        eprintln!("[{recipient}] {text}");
        Ok(())
    }
}
