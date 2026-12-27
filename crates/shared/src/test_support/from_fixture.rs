use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{memory_entry::MemoryEntry, FileSourceFixture, MemoryFileSource};
use crate::{EntryKind, FileIdentity};

impl MemoryFileSource {
    pub fn from_fixture(root: &Path, fixture: &FileSourceFixture, modified_at: Option<i64>, has_identity: bool) -> Self {
        let mut entries = BTreeMap::from([(root.to_path_buf(), MemoryEntry::Dir)]);
        let files = fixture.files.iter().map(|(name, bytes)| (root.join(name), MemoryEntry::File(bytes.clone())));
        let links = fixture.links.iter().map(|(name, target)| (root.join(name), target))
            .chain(fixture.unnamed_links.iter().map(|(name, target)| (root.join(name), target)))
            .map(|(path, target)| (path, MemoryEntry::Link(PathBuf::from(target))));
        let dirs = fixture.dirs.iter().map(|name| (root.join(name), MemoryEntry::Dir));
        let others = fixture.others.iter().map(|name| (root.join(name), MemoryEntry::Other));
        let unnamed = fixture.unnamed.iter().map(|(name, kind)| {
            let path = root.join(name);
            let entry = match kind {
                EntryKind::File => MemoryEntry::File(Vec::new()),
                EntryKind::Directory => MemoryEntry::Dir,
                EntryKind::Other => MemoryEntry::Other,
                EntryKind::Symlink => MemoryEntry::Link(PathBuf::from(name)),
            };
            (path, entry)
        });
        for (path, entry) in files.chain(links).chain(dirs).chain(others).chain(unnamed) {
            for parent in path.ancestors().skip(1).take_while(|p| *p != root) {
                entries.insert(parent.to_path_buf(), MemoryEntry::Dir);
            }
            entries.insert(path, entry);
        }
        let identities = if has_identity {
            entries.keys().cloned().zip(1..).map(|(path, inode)| (path, FileIdentity { device: 1, inode })).collect()
        } else {
            BTreeMap::new()
        };
        Self { root: root.to_path_buf(), entries, modified_at, identities }
    }
}
