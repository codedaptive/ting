use super::Completeness;

impl Completeness {
    pub fn is_complete(&self) -> bool {
        self.reasons.is_empty()
    }
}
