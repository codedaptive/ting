use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::layer_reader::LayerReader;
use super::sparse_context::sparse_context;
use super::{HeldVerdict, SparseNotRead};
use crate::Vcs;
use ::shared::{
    DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError,
    UnnamedEntry,
};
use ::source_files::DiskFileSource;

pub fn with_head_left_out_view<R>(
    vcs: &dyn Vcs,
    root: &Path,
    paths: &[String],
    read: impl FnOnce(&dyn FileSource) -> R,
) -> Result<R, SparseNotRead> {
    if paths.is_empty() {
        return Ok(read(&DiskFileSource));
    }
    let (top, prefix) = sparse_context(vcs, root).ok_or(SparseNotRead)?;
    let head = vcs.revision(root).ok();
    let mut entries = HashMap::new();
    for rel in paths {
        let bytes = head.as_ref().and_then(|revision| {
            vcs.file_bytes_at_revision(&top, revision, &format!("{prefix}{rel}"))
                .ok()
                .flatten()
        });
        entries.insert(PathBuf::from(rel), bytes);
    }
    let commit = HeadFiles { root, entries };
    Ok(read(&LayerReader {
        disk: &DiskFileSource,
        commit: &commit,
        root,
        held: &|rel| {
            if commit.entries.contains_key(Path::new(rel)) {
                HeldVerdict::NotHeld
            } else {
                HeldVerdict::Held
            }
        },
        held_prefixes: &|_| None,
    }))
}

struct HeadFiles<'a> {
    root: &'a Path,
    entries: HashMap<PathBuf, Option<Vec<u8>>>,
}

impl HeadFiles<'_> {
    fn content(&self, path: &Path) -> Result<(u64, &[u8]), FileSourceError> {
        let bytes = path.strip_prefix(self.root).ok()
            .and_then(|rel| self.entries.get(rel))
            .and_then(Option::as_deref)
            .ok_or(FileSourceError::NotFound)?;
        let size = u64::try_from(bytes.len()).map_err(|e| FileSourceError::Io(e.to_string()))?;
        Ok((size, bytes))
    }
}

impl FileSource for HeadFiles<'_> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests.iter().map(|request| {
            let (size, bytes) = self.content(&request.path)?;
            Ok(FileRead {
                path: request.path.clone(),
                size,
                modified_at: None,
                bytes: (size <= limit).then(|| bytes.to_vec()),
            })
        }).collect()
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let (size, _) = self.content(path)?;
        Ok(FileMetadata { kind: EntryKind::File, size, modified_at: None, identity: None })
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.metadata(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.content(path)?;
        Ok(path.to_path_buf())
    }

    fn is_dir(&self, _: &Path) -> bool {
        false
    }

    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> {
        Err(FileSourceError::NotFound)
    }

    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        Err(FileSourceError::NotFound)
    }

    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> {
        Err(FileSourceError::NotFound)
    }
}
