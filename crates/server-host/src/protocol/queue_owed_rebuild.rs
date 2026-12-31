use super::owed_rebuild_root::owed_rebuild_root;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::projects::folder_key;
use std::path::{Path, PathBuf};

pub(super) fn queue_owed_rebuild(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Option<PathBuf> {
    let root = owed_rebuild_root(start, exact, folder)?;
    let Some(builder) = &engine.builder else {
        return Some(root);
    };
    match builder.ensure_in(&root, &root, folder_key(&root, folder).as_deref()) {
        ProjectEnsureOutcome::OverCeiling { .. } => None,
        ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => Some(root),
        ProjectEnsureOutcome::None { .. } => Some(root),
    }
}
