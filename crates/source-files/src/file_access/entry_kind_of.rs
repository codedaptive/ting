use std::path::Path;

use ::shared::{EntryKind, FileSource, FileSourceError};

pub(crate) fn entry_kind_of(files: &dyn FileSource, path: &Path) -> Result<EntryKind, FileSourceError> {
    files.metadata(path).map(|m| m.kind)
}
