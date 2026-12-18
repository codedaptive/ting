use std::path::Path;

use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use crate::folder::{folder_key, index_folder};
use crate::registry::{
    create_private_dir, drop_marker, layer_path, register_project_over_with, registered_project_of, ProjectKind, RegisterOptions, RegisteredProject,
};
use crate::seed::discard_replaced_index;
use ::host_lock::lockfile::write_exclusive_temp;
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
    let key = HoldKey::of(&root, folder);
    let may_drop = kind == ProjectKind::Overlay
        && matches!(layer_path(state_dir, &key.root).try_exists(), Ok(false))
        && (database_path_in(&root, index_folder(folder).as_deref()).is_file() || shared.lock().building.contains(&key));
    let marker = drop_marker(state_dir, &root);
    if may_drop {
        write_marker(&marker, folder).map_err(|e| WatchSyncError::Failed(e.to_string()))?;
    }
    let registered = register_project_over_with(state_dir, &root, &opts, &default_vcs(), &|path| {
        match kind {
            ProjectKind::Index => write_marker(&marker, folder),
            ProjectKind::Overlay if may_drop => Ok(()),
            ProjectKind::Overlay => discard_replaced_index(path, folder),
        }
    }).map_err(|e| {
        if may_drop {
            if let Err(error) = std::fs::remove_file(&marker) {
                shared.log(&format!("could not remove {}: {error}", marker.display()));
            }
        }
        WatchSyncError::Failed(e.to_string())
    })?;
    if kind == ProjectKind::Index && !marker.is_file() {
        return Ok(registered);
    }
    let requested = request_layer_build(&mut shared.lock(), &key);
    if let Err(error) = requested {
        shared.log(&format!("could not queue the open of {}: {error}", key.root));
    }
    shared.notify();
    Ok(registered)
}

fn write_marker(marker: &Path, folder: Option<&str>) -> std::io::Result<()> {
    if let Some(dir) = marker.parent() {
        create_private_dir(dir)?;
    }
    let temp = write_exclusive_temp(marker, folder.unwrap_or_default())?;
    std::fs::rename(&temp, marker).inspect_err(|_| {
        let _ = std::fs::remove_file(temp);
    })
}
