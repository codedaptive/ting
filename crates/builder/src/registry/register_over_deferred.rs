use std::io;
use std::path::Path;

use super::{
    create_private_dir, drop_marker, layer_path, register_project_over_with, registered_project_of, ProjectKind,
    RegisterOptions, RegisteredProject,
};
use crate::folder_key;
use crate::seed::discard_replaced_index;
use host_lock::lockfile::write_exclusive_temp;
use shared::git::{canonical_path, default_vcs, git_common_dir};

pub fn register_over_deferred(
    state_dir: &Path,
    root: &Path,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> io::Result<RegisteredProject> {
    let root = canonical_path(root);
    let folder = folder_key(&root, folder);
    let folder = folder.as_deref();
    let common_dir = registered_project_of(state_dir, &root)
        .and_then(|rec| rec.common_dir)
        .or_else(|| git_common_dir(&root).map(|dir| dir.to_string_lossy().into_owned()));
    let opts = RegisterOptions { kind: Some(kind), base: Some(base.into()), common_dir, ..Default::default() };
    let replacing = kind == ProjectKind::Overlay
        && matches!(layer_path(state_dir, &root.to_string_lossy()).try_exists(), Ok(false));
    let marker = drop_marker(state_dir, &root);
    if replacing {
        write_marker(&marker, folder)?;
    }
    register_project_over_with(state_dir, &root, &opts, &default_vcs(), &|path| match kind {
        ProjectKind::Index => write_marker(&marker, folder),
        ProjectKind::Overlay if replacing => Ok(()),
        ProjectKind::Overlay => discard_replaced_index(path, folder),
    })
    .inspect_err(|_| {
        if replacing {
            let _ = std::fs::remove_file(marker);
        }
    })
}

fn write_marker(marker: &Path, folder: Option<&str>) -> io::Result<()> {
    if let Some(dir) = marker.parent() {
        create_private_dir(dir)?;
    }
    let temp = write_exclusive_temp(marker, folder.unwrap_or_default())?;
    std::fs::rename(&temp, marker).inspect_err(|_| {
        let _ = std::fs::remove_file(temp);
    })
}
