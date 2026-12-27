// codechi:test zut
use ccvcslib::{RevisionEntry, RevisionEntryKind::{File, Link}};
use crate::FileSourceError::{Io, NotFound};
use super::revision_entries::RevisionEntries;
use super::revision_sized_entry::revision_sized_entry;

#[test]
fn finds_the_entry_with_its_tree_size() {
    let entries: RevisionEntries = [
        (b"file".to_vec(), RevisionEntry::new(File, "id-file", "file").with_size(Some(7))),
        (b"link".to_vec(), RevisionEntry::new(Link, "id-link", "link").with_size(Some(3))),
        (b"unsized".to_vec(), RevisionEntry::new(File, "id-unsized", "unsized")),
    ].into_iter().collect();
    for (rel, expected) in [
        ("file", Ok(("id-file", 7))),
        ("link", Ok(("id-link", 3))),
        ("unsized", Err(Io("no size for unsized at the revision".into()))),
        ("missing", Err(NotFound)),
    ] {
        let actual = revision_sized_entry(&entries, rel.as_bytes()).map(|(entry, size)| (entry.id.as_str(), size));
        assert_eq!(actual, expected, "{rel}");
    }
}
