use std::path::Path;

use super::entry_kind_of;
use ::shared::{EntryKind, FileSource};

pub(crate) fn followed_kind(files: &dyn FileSource, path: &Path, listed: EntryKind) -> Option<EntryKind> {
    match listed {
        EntryKind::Symlink => entry_kind_of(files, path).ok().filter(|kind| *kind != EntryKind::Other),
        EntryKind::Other => None,
        kind => Some(kind),
    }
}
