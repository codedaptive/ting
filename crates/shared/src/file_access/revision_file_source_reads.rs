use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind as Kind, Vcs};
use crate::{DirEntry, FileSourceError};
use super::revision_file_source::RevisionFileSource;
use super::revision_kind::revision_kind;
use super::revision_listing::revision_listing;

impl<V: Vcs + ?Sized> RevisionFileSource<'_, V> {
    pub(super) fn file_size(&self, revision: &Revision, rel: &str) -> Result<u64, FileSourceError> {
        self.vcs.stored_file_size(self.root, revision, Path::new(rel))
            .map_err(|error| FileSourceError::Io(format!("{error:?}")))?
            .ok_or(FileSourceError::NotFound)
    }

    pub(super) fn file_content(&self, revision: &Revision, rel: &str) -> Result<Vec<u8>, FileSourceError> {
        self.vcs.file_bytes_at_revision(self.root, revision, rel)
            .map_err(|error| FileSourceError::Io(format!("{error:?}")))?
            .ok_or(FileSourceError::NotFound)
    }

    pub(super) fn children(&self, rel: &str, held: bool) -> Result<Vec<DirEntry>, FileSourceError> {
        let Some(revision) = self.revision else {
            return if held { Ok(vec![]) } else { Err(FileSourceError::NotFound) };
        };
        match revision_kind(self.vcs, self.root, revision, rel)? {
            Some(Kind::Folder) => revision_listing(self.vcs, self.root, revision, rel),
            _ if held => Ok(vec![]),
            None => Err(FileSourceError::NotFound),
            _ => Err(FileSourceError::NotADirectory),
        }
    }
}
