use std::path::Path;

use super::entry_kind_of;
use ::shared::{EntryKind, FileSource, FileSourceError};

pub(crate) fn walked_is_dir(files: &dyn FileSource, path: &Path, listed: EntryKind) -> Option<bool> {
    match listed {
        EntryKind::Symlink => match entry_kind_of(files, path) {
            Ok(kind) => Some(kind == EntryKind::Directory),
            Err(FileSourceError::NotAFile) => Some(false),
            Err(_) => None,
        },
        listed => Some(listed == EntryKind::Directory),
    }
}
