use ::shared::{EntryKind, FileSource};
use std::path::Path;

pub(crate) fn source_subdirectories(source: &dyn FileSource, dir: &Path) -> Vec<String> {
    let Ok(listing) = source.list_directory(dir) else {
        return Vec::new();
    };
    let mut names = listing
        .entries
        .into_iter()
        .filter(|entry| match entry.kind {
            EntryKind::Directory => true,
            EntryKind::Symlink => source
                .metadata(&dir.join(&entry.name))
                .is_ok_and(|metadata| metadata.kind == EntryKind::Directory),
            EntryKind::File | EntryKind::Other => false,
        })
        .map(|entry| entry.name)
        .collect::<Vec<_>>();
    names.sort();
    names
}
