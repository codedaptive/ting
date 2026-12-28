use std::path::Path;

use ::ccvcslib::Vcs;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::{canonical_path, default_vcs};
use ::shared::{FileSource, HeldPaths, RevisionFileSource};

use super::{sparse_hold_of, sparse_top_of, SparseHold};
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
    let top = match sparse_hold_of(vcs, &sparse_top_of(vcs, root), path) {
        SparseHold::Held => return held(),
        SparseHold::Unknown => return None,
        SparseHold::LeftOut(_) if flat => return None,
        SparseHold::LeftOut(top) => top,
    };
    let revision = vcs.revision(root).ok()?;
    let head = RevisionFileSource::new(
        vcs,
        &top,
        Some(&revision),
        Some(HeldPaths { source: files, is_held: &|_| false }),
    );
    head.read_file(&canonical_path(root).join(path), u64::MAX).ok()?.bytes
}
