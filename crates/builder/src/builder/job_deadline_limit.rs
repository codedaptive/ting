use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct JobDeadline {
    pub(super) limit: Duration,
    pub(super) setting: &'static str,
}
