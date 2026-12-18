use super::StatusCliCommand;
use std::sync::Arc;

impl StatusCliCommand {
    pub fn holding(hold: Arc<dyn Fn(&str) + Send + Sync>) -> StatusCliCommand {
        Self { hold: Some(hold) }
    }
}
