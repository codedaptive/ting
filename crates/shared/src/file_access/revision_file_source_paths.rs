use std::path::{Path, MAIN_SEPARATOR};

use ccvcslib::Vcs;
use crate::FileSourceError;
use super::load_revision_entries::load_revision_entries;
use super::revision_entries::RevisionEntries;
use super::revision_file_source::RevisionFileSource;
use super::revision_place::RevisionPlace::{self, Held, LeftOut, Outside};

impl<'a, V: Vcs + ?Sized> RevisionFileSource<'a, V> {
    pub(super) fn entries(&self) -> Result<&RevisionEntries, FileSourceError> {
        let revision = self.revision.ok_or(FileSourceError::NotFound)?;
        self.entries.get_or_init(|| load_revision_entries(self.vcs, self.root, revision)).as_ref().map_err(Clone::clone)
    }

    pub(super) fn is_held(&self, rel: &[u8]) -> bool {
        self.held.is_some_and(|held| (held.is_held)(&String::from_utf8_lossy(rel)))
    }

    pub(super) fn place(&self, path: &Path) -> Result<RevisionPlace<'a>, FileSourceError> {
        let Ok(rel) = path.strip_prefix(self.root) else {
            return self.held.map(|held| Outside(held.source)).ok_or(FileSourceError::NotFound);
        };
        let rel: Vec<u8> = rel.as_os_str().as_encoded_bytes().iter()
            .map(|&byte| if char::from(byte) == MAIN_SEPARATOR { b'/' } else { byte })
            .collect();
        Ok(match self.held.filter(|_| self.is_held(&rel)) {
            Some(held) => Held(held.source, rel),
            None => LeftOut(rel),
        })
    }
}
