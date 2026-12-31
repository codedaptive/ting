use super::{read_view, SparseTop, ViewFailed};
use ::ccvcslib::Vcs;
use ::shared::{FileSource, FileSourceError};
use std::path::Path;

pub(crate) fn revision_bytes(
    vcs: &(impl Vcs + Sync),
    root: &Path,
    files: &dyn FileSource,
    top: &SparseTop,
    path: &str,
) -> Result<Option<Vec<u8>>, ViewFailed> {
    read_view(vcs, root, files, top, |source, folder| {
        let absolute = folder.join(path);
        if !absolute.starts_with(folder) {
            return Ok(None);
        }
        match source.read_file(&absolute, u64::MAX) {
            Ok(read) => Ok(read.bytes),
            Err(FileSourceError::NotFound) => Ok(None),
            Err(_) => Err(ViewFailed),
        }
    })?
}
