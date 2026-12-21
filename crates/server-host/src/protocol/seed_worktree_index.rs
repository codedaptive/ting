use super::CallReadiness;
use super::seed_worktree_index_in::seed_worktree_index_in;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use std::path::Path;

pub(super) fn seed_worktree_index(
    engine: &Engine,
    project_path: &Path,
    anchor: &RepoAnchor,
    readiness: &mut CallReadiness,
    ask: bool,
) -> Result<Option<String>, String> {
    seed_worktree_index_in(engine, project_path, anchor, None, None, readiness, ask)
}
