use super::{revision_bytes, sparse_read_of, SparseRead, SparseTop, Unread, ViewFailed};
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::FileSource;
use std::path::Path;

pub fn view_file_bytes(
    project: &IndexedProject,
    top: &SparseTop,
    path: &str,
) -> Result<Option<Vec<u8>>, ViewFailed> {
    view_file_bytes_with(
        &default_vcs(),
        project.root(),
        project.file_source(),
        !project.has_base(),
        top,
        path,
    )
}

pub(crate) fn view_file_bytes_with(
    vcs: &(impl Vcs + Sync),
    root: &Path,
    files: &dyn FileSource,
    flat: bool,
    top: &SparseTop,
    path: &str,
) -> Result<Option<Vec<u8>>, ViewFailed> {
    match sparse_read_of(vcs, top, path, !flat) {
        SparseRead::Disk => Ok(path_within_root_in(files, root, path)
            .and_then(|absolute| files.read_file(&absolute, u64::MAX).ok()?.bytes)),
        SparseRead::Unread(Unread::LeftOut) => Ok(None),
        SparseRead::Unread(Unread::Unknown) => Err(ViewFailed),
        SparseRead::View(_) => revision_bytes(vcs, root, files, top, path),
    }
}
