use std::path::Path;

use super::close_held_root::close_held_root;
use super::rehold_root::rehold_root;
use super::service_shared::ServiceShared;
use crate::folder::{folder_key, index_folder};
use crate::registry::{
    layer_path, register_project_over_with, registered_project_of, ProjectKind, RegisterOptions, RegisteredProject,
};
use crate::seed::{discard_index_files, discard_replaced_index};
use ::shared::git::{canonical_path, default_vcs, git_common_dir};
use ::store::location::database_path_in;
use ::watch_sync::WatchSyncError;

pub(super) fn register_root(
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
        .or_else(|| git_common_dir(&root).map(|dir| dir.to_string_lossy().into_owned()));
    let opts = RegisterOptions { kind: Some(kind), base: Some(base.into()), common_dir, ..Default::default() };
    let may_drop = database_path_in(&root, index_folder(folder).as_deref()).is_file()
        && matches!(layer_path(state_dir, &root.to_string_lossy()).try_exists(), Ok(false));
    if may_drop {
        close_held_root(shared, &root, folder).map_err(WatchSyncError::Failed)?;
    }
    let discard: &dyn Fn(&Path) -> std::io::Result<()> =
        if may_drop { &|root| discard_index_files(root, folder) } else { &|root| discard_replaced_index(root, folder) };
    let registered = register_project_over_with(state_dir, &root, &opts, &default_vcs(), discard);
    let reopened = if may_drop { rehold_root(shared, &root, folder) } else { Ok(()) };
    let record = registered.map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    reopened.map_err(|message| {
        let layer = match kind {
            ProjectKind::Overlay => "an overlay",
            ProjectKind::Index => "an index layer",
        };
        WatchSyncError::Failed(format!(
            "{} is registered as {layer} over {base}, but its open failed: {message}",
            root.display()
        ))
    })?;
    Ok(record)
}
