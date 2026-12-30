use super::Channel;

pub struct Email {
    pub from: String,
}

impl Channel for Email {
    fn name(&self) -> &str {
        "email"
    }

    fn send(&self, recipient: &str, text: &str) -> Result<(), String> {
        if !recipient.contains('@') {
            return Err(format!("not an address: {recipient}"));
        }
        println!("From: {}\nTo: {recipient}\n{text}", self.from);
        Ok(())
    }

    fn format(&self, subject: &str, body: &str) -> String {
        format!("Subject: {subject}\n\n{body}\n\n-- \nsent by {}", self.from)
    }
}
