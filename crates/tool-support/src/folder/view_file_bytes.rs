use std::path::Path;

use ::ccvcslib::{Vcs, VcsError};
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::{FileSource, HeldPaths, RevisionFileSource};

use crate::project::IndexedProject;

pub fn view_file_bytes(project: &IndexedProject, path: &str) -> Option<Vec<u8>> {
    view_file_bytes_with(&default_vcs(), project.root(), project.file_source(), !project.has_base(), path)
}

pub(crate) fn view_file_bytes_with(
    vcs: &(impl Vcs + Sync),
    root: &Path,
    files: &dyn FileSource,
    flat: bool,
    path: &str,
) -> Option<Vec<u8>> {
    let held = || {
        files
            .read_file(&path_within_root_in(files, root, path)?, u64::MAX)
            .ok()?
            .bytes
    };
    let top = match vcs.working_copy_root(root) {
        Ok(top) => canonical_path(&top),
        Err(VcsError::NotAWorkingCopy) => return held(),
        Err(_) => return None,
    };
    let canonical_root = canonical_path(root);
    let Ok(below) = canonical_root.strip_prefix(&top) else {
        return held();
    };
    let prefix: String = below
        .components()
        .map(|part| format!("{}/", part.as_os_str().to_string_lossy()))
        .collect();
    if Path::new(path).is_absolute() || !vcs.sparse_leaves_out(&top, &format!("{prefix}{path}")).ok()? {
        return held();
    }
    if flat {
        return None;
    }
    let revision = vcs.revision(root).ok()?;
    let head = RevisionFileSource::new(
        vcs,
        &top,
        Some(&revision),
        Some(HeldPaths { source: files, is_held: &|_| false }),
    );
    head.read_file(&canonical_root.join(path), u64::MAX).ok()?.bytes
}
