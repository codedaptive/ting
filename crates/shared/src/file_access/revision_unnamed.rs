use std::path::{Path, PathBuf};

use crate::{EntryKind, UnnamedEntry};
use super::raw_path::raw_path;

pub(crate) fn revision_unnamed(dir: &Path, name: &[u8], kind: EntryKind) -> (UnnamedEntry, PathBuf) {
    let path = raw_path(dir, name);
    let entry = UnnamedEntry::new(&path, kind, String::from_utf8_lossy(name).into_owned(), None);
    (entry, path)
}
