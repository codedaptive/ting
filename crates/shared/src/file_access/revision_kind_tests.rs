// codechi:test zut
use ccvcslib::{RevisionEntry, RevisionEntryKind::*};
use super::revision_entries::RevisionEntries;
use super::revision_kind::revision_kind;

#[test]
fn kinds() {
    let entries: RevisionEntries = [
        (b"dx/y".to_vec(), RevisionEntry::new(File, "a", "dx/y")),
        (b"dir/link".to_vec(), RevisionEntry::new(Link, "b", "dir/link")),
        (b"sub".to_vec(), RevisionEntry::new(NestedRepository, "c", "sub")),
    ].into_iter().collect();
    for (label, rel, expected) in [
        ("root", &b""[..], Some(Folder)), ("implicit folder", &b"dir"[..], Some(Folder)),
        ("link", &b"dir/link"[..], Some(Link)), ("nested repository", &b"sub"[..], Some(NestedRepository)),
        ("partial component", &b"d"[..], None), ("missing", &b"missing"[..], None),
    ] {
        assert_eq!(revision_kind(&entries, rel), expected, "{label}");
    }
}
