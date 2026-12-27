use super::cli_root::CliRoot;
use crate::builder::ProjectEnsureOutcome;

impl CliRoot {
    pub(super) fn from_ensure(outcome: ProjectEnsureOutcome, none: CliRoot) -> CliRoot {
        match outcome {
            ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => Self::Building(root),
            ProjectEnsureOutcome::OverCeiling { root, levels } => Self::OverCeiling(root, levels),
            ProjectEnsureOutcome::None { .. } => none,
        }
    }
}
