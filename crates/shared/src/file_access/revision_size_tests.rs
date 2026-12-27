// codechi:test zut
use ccvcslib::{RevisionEntry, RevisionEntryKind::File};
use crate::FileSourceError;
use super::revision_entries::RevisionEntries;
use super::revision_size::revision_size;

#[test]
fn revision_size_returns_entry_size_or_io() {
    let entries: RevisionEntries = [
        (b"sized".to_vec(), RevisionEntry::new(File, "sized", "sized").with_size(Some(7))),
        (b"unsized".to_vec(), RevisionEntry::new(File, "unsized", "unsized")),
    ].into_iter().collect();
    for (path, expected) in [
        (&b"sized"[..], Some(7)),
        (&b"unsized"[..], None),
        (&b"missing"[..], None),
    ] {
        let actual = revision_size(&entries, path);
        match expected {
            Some(size) => assert_eq!(actual, Ok(size), "{path:?}"),
            None => assert!(matches!(&actual, Err(FileSourceError::Io(_))), "{path:?}: {actual:?}"),
        }
    }
}
