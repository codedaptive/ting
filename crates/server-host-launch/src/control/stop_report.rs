//! A stop's outcome and the server it was about.

use super::StopOutcome;

/// What `stop_server` did, and the pid and version of the lock it judged (None without a readable lock).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopReport {
    pub outcome: StopOutcome,
    pub pid: Option<u32>,
    pub version: Option<String>,
}
