use super::{ProjectEnsureOutcome, UnbuiltDirectory};
use ::builder::EnsureOutcome;

pub(super) fn project_ensure_outcome_from_sync(outcome: EnsureOutcome) -> ProjectEnsureOutcome {
    match outcome {
        EnsureOutcome::Ready { root } => ProjectEnsureOutcome::Ready { root: root.into() },
        EnsureOutcome::Building { root } => ProjectEnsureOutcome::Building { root: root.into() },
        EnsureOutcome::Failed { message } => ProjectEnsureOutcome::Failed { message },
        EnsureOutcome::NoIndex { worktree, unbuilt } => ProjectEnsureOutcome::None {
            worktree: worktree.map(Into::into),
            unbuilt: unbuilt.map(|note| UnbuiltDirectory {
                root: note.root.into(),
                unsafe_reason: note.unsafe_reason,
            }),
        },
    }
}
