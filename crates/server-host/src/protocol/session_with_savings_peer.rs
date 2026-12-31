use super::Session;

impl Session {
    pub fn with_savings_peer(mut self, session: Option<String>, tokens_saved: Option<String>) -> Session {
        self.savings_session = session.unwrap_or_default();
        self.savings_tokens_env = tokens_saved;
        self
    }
}
