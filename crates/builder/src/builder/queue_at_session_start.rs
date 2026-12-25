use std::path::{Path, PathBuf};

use super::hold_key::HoldKey;
use super::nearest_root::nearest_root;
use super::nearest_source::nearest_source;
use super::queue_layer_build::queue_layer_build;
use super::queue_seed::queue_seed;
use super::service_shared::ServiceShared;
use super::SessionStartQueued::{self, Copy, Layer, Nothing};
use crate::folder::{index_folder, is_rebuild_in_progress_in};
use crate::registry::{copy_in_applies, own_layer_folder, project_layer_of, ProjectKind};
use ::shared::git::{canonical_path, default_vcs};
use ::shared::sensitive_path::validate_project_path_with_home;
use ::store::location::database_path_in;

pub(super) fn queue_at_session_start(
    shared: &ServiceShared,
    project_path: &str,
    folder: Option<&str>,
) -> SessionStartQueued {
    queue_at_session_start_with(shared, project_path, folder, &nearest_source)
}

pub(super) fn queue_at_session_start_with(
    shared: &ServiceShared,
    project_path: &str,
    folder: Option<&str>,
    find: &dyn Fn(&Path, Option<&str>) -> Option<(PathBuf, PathBuf)>,
) -> SessionStartQueued {
    let path = canonical_path(Path::new(project_path));
    if !path.is_dir() {
        return Nothing;
    }
    let state_dir = &shared.options.state_dir;
    let root = nearest_root(state_dir, &path, folder);
    if validate_project_path_with_home(&root, shared.options.home.as_deref()).is_some() {
        return Nothing;
    }
    let key = HoldKey::of(&root, folder);
    if own_layer_folder(&default_vcs(), &root)
        || project_layer_of(state_dir, &root).is_some_and(|layer| layer.kind == ProjectKind::Overlay)
    {
        return if queue_layer_build(shared, &root, &key) { Layer { root: key.root } } else { Nothing };
    }
    if (shared.options.env)("CCTING_NO_AUTO_SEED").as_deref() == Some("1")
        || database_path_in(&root, index_folder(folder).as_deref()).is_file()
        || is_rebuild_in_progress_in(&root, key.folder.as_deref())
    {
        return Nothing;
    }
    let Some((worktree, source)) = find(&root, folder) else {
        return Nothing;
    };
    queue_copy(shared, &worktree, folder, &source)
}

fn queue_copy(shared: &ServiceShared, worktree: &Path, folder: Option<&str>, source: &Path) -> SessionStartQueued {
    if !copy_in_applies(&shared.options.state_dir, &default_vcs(), worktree) {
        return Nothing;
    }
    let key = HoldKey::of(worktree, folder);
    let mut state = shared.lock();
    if state.stopping || state.building.contains(&key) {
        return Nothing;
    }
    let result = queue_seed(shared, &mut state, &key, source);
    drop(state);
    if let Err(error) = result {
        shared.log(&format!("could not queue the seed of {} from {}: {error}", key.root, source.display()));
        return Nothing;
    }
    Copy { root: key.root, source: source.display().to_string() }
}
