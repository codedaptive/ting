use std::path::{Path, PathBuf};

use ::ccvcslib::{Revision, Vcs};
use ::shared::{DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError};

pub struct RevisionFileSource<'a, V: Vcs> {
    pub(super) vcs: &'a V,
    pub(super) root: &'a Path,
    pub(super) revision: Option<&'a Revision>,
}

impl<V: Vcs + Sync> FileSource for RevisionFileSource<'_, V> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests
            .iter()
            .map(|request| {
                let relative = request.path.strip_prefix(self.root).ok().and_then(Path::to_str)
                    .ok_or(FileSourceError::NotFound)?;
                if let Some(size) = request.size.filter(|&size| size > limit) {
                    return Ok(FileRead { path: request.path.clone(), size, modified_at: None, bytes: None });
                }
                let revision = self.revision.ok_or(FileSourceError::NotFound)?;
                let bytes = self.vcs.file_bytes_at_revision(self.root, revision, relative)
                    .map_err(|error| FileSourceError::Io(format!("{error:?}")))?
                    .ok_or(FileSourceError::NotFound)?;
                let size = u64::try_from(bytes.len()).map_err(|error| FileSourceError::Io(error.to_string()))?;
                Ok(FileRead {
                    path: request.path.clone(),
                    size,
                    modified_at: None,
                    bytes: (size <= limit).then_some(bytes),
                })
            })
            .collect()
    }

    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> {
        Err(FileSourceError::NotADirectory)
    }

    fn is_dir(&self, _: &Path) -> bool {
        false
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        Ok(path.to_path_buf())
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        Ok(FileMetadata {
            kind: EntryKind::File,
            size: self.read_file(path, 0)?.size,
            modified_at: None,
            identity: None,
        })
    }
}
