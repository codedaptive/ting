//! Observable result of the same teardown boundary used by Reaper and TestDir.
use super::GuardEvent;

#[derive(Debug)]
pub struct GuardReport {
    pub events: Vec<GuardEvent>,
    pub diagnostic: Option<String>,
}
