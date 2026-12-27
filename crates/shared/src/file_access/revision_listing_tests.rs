// codechi:test zut
use std::path::Path;
use ccvcslib::{RevisionEntry, RevisionEntryKind as K};
use crate::EntryKind::*;
use super::revision_entries::RevisionEntries;
use super::revision_listing::revision_listing;

#[test]
fn lists_distinct_direct_children() {
    let entries: RevisionEntries = [
        (b"d/run".to_vec(), RevisionEntry::new(K::ExecutableFile, "a", "d/run")),
        (b"d/run\npiece".to_vec(), RevisionEntry::new(K::File, "b", "d/run\npiece")),
        (b"d/sub/a".to_vec(), RevisionEntry::new(K::File, "c", "d/sub/a")),
        (b"d/sub/b".to_vec(), RevisionEntry::new(K::File, "d", "d/sub/b")),
        (b"link".to_vec(), RevisionEntry::new(K::Link, "e", "link")),
        (b"sub".to_vec(), RevisionEntry::new(K::NestedRepository, "f", "sub")),
    ].into_iter().collect();
    for (label, rel, expected) in [
        ("root", &b""[..], vec![("d", Directory), ("link", Symlink), ("sub", Other)]),
        ("directory", &b"d"[..], vec![("run", File), ("run\npiece", File), ("sub", Directory)]),
        ("missing", &b"missing"[..], vec![]), ("file", &b"d/run"[..], vec![]),
    ] {
        let (named, unnamed) = revision_listing(&entries, Path::new("/repo"), rel);
        assert_eq!(named.iter().map(|e| (e.name.as_str(), e.kind)).collect::<Vec<_>>(), expected, "{label}");
        assert!(unnamed.is_empty(), "{label}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let mut entries = entries;
        entries.insert(b"d/bad\xff.rs".to_vec(), RevisionEntry::new(K::File, "x", "d/bad").with_path_bytes(b"d/bad\xff.rs".to_vec()));
        let (_, unnamed) = revision_listing(&entries, Path::new("/repo/d"), b"d");
        assert_eq!(unnamed.len(), 1, "invalid name");
        assert_eq!((unnamed[0].0.kind, unnamed[0].0.extension.as_deref(), &unnamed[0].0.target), (File, Some(&b"rs"[..]), &None));
        assert_eq!(unnamed[0].1.file_name().unwrap().as_bytes(), b"bad\xff.rs");
    }
}
