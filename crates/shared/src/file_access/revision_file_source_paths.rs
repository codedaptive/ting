use std::path::{Path, MAIN_SEPARATOR};

use ccvcslib::Vcs;
use crate::FileSourceError;
use super::revision_file_source::RevisionFileSource;

impl<V: Vcs + ?Sized> RevisionFileSource<'_, V> {
    pub(super) fn relative(&self, path: &Path) -> Result<Option<String>, FileSourceError> {
        let Ok(rel) = path.strip_prefix(self.root) else { return Ok(None) };
        rel.to_str().map(|rel| Some(rel.replace(MAIN_SEPARATOR, "/"))).ok_or(FileSourceError::NotFound)
    }

    pub(super) fn left_out(&self, path: &Path) -> Result<Option<String>, FileSourceError> {
        Ok(self.relative(path)?.filter(|rel| !(self.is_held)(rel)))
    }
}
