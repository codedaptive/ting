use super::status_facts::StatusFacts;

impl StatusFacts {
    pub(super) fn unread_message(&self) -> Option<String> {
        if self.not_read_in_time.is_empty() {
            return None;
        }
        let names = self.not_read_in_time.iter().map(|part| part.text_name()).collect::<Vec<_>>().join(", ");
        Some(format!("Not read in time: {names}"))
    }
}
