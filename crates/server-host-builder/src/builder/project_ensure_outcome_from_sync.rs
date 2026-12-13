//! Translate the sync client's wire outcome into the server-owned lifecycle seam.

use super::{ProjectEnsureOutcome, UnbuiltDirectory};
use ::builder::EnsureOutcome;

/// Preserve sync's path spelling and optional lifecycle notes without resolving paths or interpreting
/// free-text unsafe reasons.
pub(super) fn project_ensure_outcome_from_sync(outcome: EnsureOutcome) -> ProjectEnsureOutcome {
    match outcome {
        EnsureOutcome::Ready { root } => ProjectEnsureOutcome::Ready { root: root.into() },
        EnsureOutcome::Building { root } => ProjectEnsureOutcome::Building { root: root.into() },
        EnsureOutcome::NoIndex { worktree, unbuilt } => ProjectEnsureOutcome::None {
            worktree: worktree.map(Into::into),
            unbuilt: unbuilt.map(|note| UnbuiltDirectory {
                root: note.root.into(),
                unsafe_reason: note.unsafe_reason,
            }),
        },
    }
}
