use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ccvcslib::RevisionEntryKind as Kind;
use crate::{DirEntry, EntryKind, UnnamedEntry};
use super::revision_entries::RevisionEntries;
use super::revision_unnamed::revision_unnamed;

pub(crate) fn revision_listing(
    entries: &RevisionEntries, dir: &Path, rel: &[u8],
) -> (Vec<DirEntry>, Vec<(UnnamedEntry, PathBuf)>) {
    let prefix = if rel.is_empty() { Vec::new() } else { [rel, b"/"].concat() };
    let mut children = BTreeMap::new();
    for (path, entry) in entries.range(prefix.clone()..) {
        let Some(rest) = path.strip_prefix(prefix.as_slice()) else { break };
        let (name, kind) = match rest.iter().position(|&b| b == b'/') {
            Some(end) => (&rest[..end], EntryKind::Directory),
            None => (rest, entry_kind(entry.kind())),
        };
        children.entry(name).or_insert(kind);
    }
    let mut named = Vec::new();
    let mut unnamed = Vec::new();
    for (name, kind) in children {
        match std::str::from_utf8(name) {
            Ok(name) => named.push(DirEntry { name: name.into(), kind }),
            Err(_) => unnamed.push(revision_unnamed(dir, name, kind)),
        }
    }
    (named, unnamed)
}

fn entry_kind(kind: Kind) -> EntryKind {
    match kind {
        Kind::File | Kind::ExecutableFile => EntryKind::File,
        Kind::Folder => EntryKind::Directory,
        Kind::Link => EntryKind::Symlink,
        Kind::NestedRepository => EntryKind::Other,
    }
}
