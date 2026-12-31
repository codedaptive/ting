use std::path::PathBuf;

use super::KeptReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEntry {
    pub path: PathBuf,
    pub reason: KeptReason,
}
