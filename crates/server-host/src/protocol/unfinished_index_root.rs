use super::cli_root::CliRoot;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::protocol::QueuePlace;
use std::path::PathBuf;

pub(super) fn unfinished_index_root(builder: &dyn ProjectBuilder, root: PathBuf, key: Option<&str>) -> CliRoot {
    if let Some(QueuePlace::Queued { .. } | QueuePlace::Running) = builder.queue_place_in(&root, key, true) {
        return CliRoot::Building(root);
    }
    match builder.ensure_in(&root, &root, key) {
        ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => CliRoot::Building(root),
        ProjectEnsureOutcome::OverCeiling { root, levels } => CliRoot::OverCeiling(root, levels),
        ProjectEnsureOutcome::None { .. } => CliRoot::Ready(root),
    }
}
