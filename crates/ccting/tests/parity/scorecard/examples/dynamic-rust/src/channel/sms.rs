use super::Channel;

const LIMIT: usize = 160;

pub struct Sms;

impl Channel for Sms {
    fn name(&self) -> &str {
        "sms"
    }

    fn send(&self, recipient: &str, text: &str) -> Result<(), String> {
        if !recipient.starts_with('+') {
            return Err(format!("not a phone number: {recipient}"));
        }
        let clipped: String = text.chars().take(LIMIT).collect();
        println!("SMS {recipient}: {clipped}");
        Ok(())
    }
}
