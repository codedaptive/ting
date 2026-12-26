
use std::path::Path;

use super::cold_build_root::cold_build_root;
use super::hold_indexed::hold_indexed;
use super::hold_key::HoldKey;
use super::nearest_root::nearest_root;
use super::queue_layer_build::queue_layer_build;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::{EnsureOutcome, UnbuiltDirectory};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::own_layer_folder;
use crate::seed::is_abandoned_index;
use ::repo_state::git_worktree_root;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::sensitive_directory_refusal_with_home;
use ::store::location::database_path_in;

pub(super) fn ensure_root(shared: &ServiceShared, project_path: &str, folder: Option<&str>) -> EnsureOutcome {
    let path = canonical_path(Path::new(project_path));
    let home = shared.options.home.as_deref();
    if let Some(refused) = sensitive_refusal(&path, home) {
        return refused;
    }
    if !path.is_dir() {
        return EnsureOutcome::NoIndex { unbuilt: None };
    }
    let root = nearest_root(&path, folder);
    if let Some(refused) = sensitive_refusal(&root, home) {
        return refused;
    }
    if !root.is_dir() {
        return EnsureOutcome::NoIndex { unbuilt: None };
    }
    let key = HoldKey::of(&root, folder);
    if own_layer_folder(&default_vcs(), &root) {
        if shared.lock().building.contains(&key) {
            return EnsureOutcome::Building { root: key.root };
        }
        return ensure_layer(shared, &root, key);
    }
    ensure_plain(shared, &path, &root, key)
}

fn sensitive_refusal(dir: &Path, home: Option<&Path>) -> Option<EnsureOutcome> {
    let reason = sensitive_directory_refusal_with_home(dir, home)?;
    Some(EnsureOutcome::NoIndex { unbuilt: Some(UnbuiltDirectory { root: root_key(dir), unsafe_reason: Some(reason) }) })
}

fn ensure_plain(shared: &ServiceShared, path: &Path, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    let db = database_path_in(root, index_folder(folder).as_deref());
    let indexed = db.is_file();
    if indexed && ::store::Store::needs_rebuild(&db) {
        return cold_build_root(shared, root, key, false, false, true);
    }
    let abandoned = |root: &Path| is_abandoned_index(root, &|p| is_rebuild_in_progress_in(p, folder), folder);
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1") {
        return if indexed && !abandoned(root) {
            hold_indexed(shared, root, key)
        } else {
            EnsureOutcome::NoIndex { unbuilt: None }
        };
    }
    if shared.lock().building.contains(&key) {
        return EnsureOutcome::Building { root: key.root };
    }
    if !indexed {
        return ensure_unindexed(shared, root, key);
    }
    if abandoned(root) {
        return ensure_abandoned(shared, path, root, key);
    }
    hold_indexed(shared, root, key)
}

fn ensure_layer(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    if !queue_layer_build(shared, root, &key) {
        return hold_indexed(shared, root, key);
    }
    EnsureOutcome::Building { root: key.root }
}

fn ensure_unindexed(shared: &ServiceShared, root: &Path, key: HoldKey) -> EnsureOutcome {
    let folder = key.folder.as_deref();
    if is_rebuild_in_progress_in(root, folder) {
        return EnsureOutcome::Building { root: key.root };
    }
    if database_path_in(root, index_folder(folder).as_deref()).parent().is_some_and(Path::is_dir) {
        shared.lock().failed_builds.remove(&key);
    }
    cold_build_root(shared, root, key, false, false, true)
}

fn ensure_abandoned(shared: &ServiceShared, path: &Path, root: &Path, key: HoldKey) -> EnsureOutcome {
    if git_worktree_root(&default_vcs(), path).is_some_and(|worktree| root_key(&worktree) == key.root) {
        return cold_build_root(shared, root, key, true, false, true);
    }
    EnsureOutcome::NoIndex { unbuilt: None }
}
