use super::UnbuiltDirectory;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectEnsureOutcome {
    Ready { root: PathBuf },
    Building { root: PathBuf },
    Failed { message: String },
    None {
        worktree: Option<PathBuf>,
        unbuilt: Option<UnbuiltDirectory>,
    },
}
