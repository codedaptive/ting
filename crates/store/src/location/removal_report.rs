use std::path::PathBuf;

use super::{KeptEntry, RemovalFailure};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemovalReport {
    pub kept: Vec<KeptEntry>,
    pub unlinked: Vec<PathBuf>,
    pub not_removed: Vec<PathBuf>,
    pub failure: Option<RemovalFailure>,
}
