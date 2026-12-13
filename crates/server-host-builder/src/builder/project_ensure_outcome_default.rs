//! `ProjectEnsureOutcome::default`: no index and no lifecycle metadata.

use super::ProjectEnsureOutcome;

impl Default for ProjectEnsureOutcome {
    fn default() -> Self {
        Self::None {
            worktree: None,
            unbuilt: None,
        }
    }
}
