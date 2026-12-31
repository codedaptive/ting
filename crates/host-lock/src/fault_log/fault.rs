use super::FaultReason;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub reason: FaultReason,
    pub folder: PathBuf,
    pub lost: Duration,
}
