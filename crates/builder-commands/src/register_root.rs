use builder_ensure::{close_held_root, rehold_root};
use builder_folder::{folder_key, index_folder};
use builder_holds::ServiceShared;
use builder_registry::{layer_path, register_project_over_with, registered_project_of, RegisterOptions, RegisteredProject};
use index_data::ProjectKind;
use builder_seed::{discard_index_files, discard_replaced_index};
use shared_paths::canonical_path;
use shared_git::default_vcs;
use vcs_worktree::common_dir;
use std::path::Path;
use store_location::database_path_in;
use watch_sync_errors::WatchSyncError;

/// Registers `root` over `base` as a `kind` layer (`register_project_over_with`, the base checked) and returns the
/// record written. The record is the root's whatever the folder (it serves every folder); the index it may drop,
/// close and hold again is the one in `folder` (None: the default folder), its base's in the same folder (SPEC rule
/// 39). The common dir is the one already recorded, else the root's git common dir. When the root has an
/// index and no layer file yet, so the registration may drop that index, the index is first closed in this builder
/// with `writer.pid` and `rebuild.pid` kept this process's (`close_held_root`), dropped without taking a lock
/// (`discard_index_files`), and the root opened again afterwards (`rehold_root`) whatever the registration answered:
/// an overlay's open builds it, an index layer's dropped index is cold-built. Otherwise a replaced index is dropped
/// with `discard_replaced_index`, which refuses while this process holds the root's locks. Fails with `Failed`
/// carrying the registry's reason unchanged, or "the index of <root> is in use" when the root could not be closed.
pub fn register_root(
    shared: &ServiceShared,
    root: &str,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> Result<RegisteredProject, WatchSyncError> {
    let state_dir = &shared.options.state_dir;
    let root = canonical_path(Path::new(root));
    let folder = folder_key(&root, folder);
    let folder = folder.as_deref();
    let common_dir = registered_project_of(state_dir, &root)
        .and_then(|rec| rec.common_dir)
        .or_else(|| common_dir(&shared_git::default_vcs(), &root).map(|dir| dir.to_string_lossy().into_owned()));
    let opts = RegisterOptions { kind: Some(kind), base: Some(base.into()), common_dir, ..Default::default() };
    let may_drop = database_path_in(&root, index_folder(folder).as_deref()).is_file()
        && matches!(layer_path(state_dir, &root.to_string_lossy()).try_exists(), Ok(false));
    if may_drop {
        close_held_root(shared, &root, folder).map_err(WatchSyncError::Failed)?;
    }
    let discard: &dyn Fn(&Path) -> std::io::Result<()> =
        if may_drop { &|root| discard_index_files(root, folder) } else { &|root| discard_replaced_index(root, folder) };
    let registered = register_project_over_with(state_dir, &root, &opts, &default_vcs(), discard);
    if may_drop {
        rehold_root(shared, &root, folder);
    }
    registered.map_err(|e| WatchSyncError::Failed(e.to_string()))
}
