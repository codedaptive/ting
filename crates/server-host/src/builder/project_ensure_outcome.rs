use super::UnbuiltDirectory;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectEnsureOutcome {
    Ready { root: PathBuf },
    Building { root: PathBuf },
    OverCeiling { root: PathBuf, levels: usize },
    None { unbuilt: Option<UnbuiltDirectory> },
}
