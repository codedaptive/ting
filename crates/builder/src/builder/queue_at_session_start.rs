use std::path::Path;

use super::cold_build_root::cold_build_root;
use super::hold_key::HoldKey;
use super::nearest_root::nearest_root;
use super::queue_layer_build::queue_layer_build;
use super::service_shared::ServiceShared;
use super::EnsureOutcome;
use super::SessionStartQueued::{self, ColdBuild, Layer, Nothing};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::own_layer_folder;
use crate::seed::is_abandoned_index;
use ::repo_state::git_worktree_root;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::database_path_in;
use ::store::Store;

pub(super) fn queue_at_session_start(
    shared: &ServiceShared,
    project_path: &str,
    folder: Option<&str>,
) -> SessionStartQueued {
    let path = canonical_path(Path::new(project_path));
    if !path.is_dir() {
        return Nothing;
    }
    let root = nearest_root(&path, folder);
    if validate_project_path_with_home(&root, shared.options.home.as_deref()).is_some() {
        return Nothing;
    }
    let vcs = default_vcs();
    if own_layer_folder(&vcs, &root) {
        let key = HoldKey::of(&root, folder);
        return if queue_layer_build(shared, &root, &key) { Layer { root: key.root } } else { Nothing };
    }
    match git_worktree_root(&vcs, &root) {
        Some(checkout) => queue_plain_build(shared, &checkout, HoldKey::of(&checkout, folder)),
        None => Nothing,
    }
}

fn queue_plain_build(shared: &ServiceShared, root: &Path, key: HoldKey) -> SessionStartQueued {
    let folder = key.folder.as_deref();
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1") || is_rebuild_in_progress_in(root, folder) {
        return Nothing;
    }
    let abandoned = is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    let db = database_path_in(root, index_folder(folder).as_deref());
    if db.is_file() && !abandoned && !Store::needs_rebuild(&db) {
        return Nothing;
    }
    {
        let state = shared.lock();
        if state.stopping || state.building.contains(&key) {
            return Nothing;
        }
    }
    match cold_build_root(shared, root, key, abandoned, false, false) {
        EnsureOutcome::Building { root } => ColdBuild { root },
        EnsureOutcome::Ready { .. } | EnsureOutcome::NoIndex { .. } => Nothing,
    }
}
