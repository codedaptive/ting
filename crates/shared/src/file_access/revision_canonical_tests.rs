// codechi:test zut
use std::path::Path;
use ccvcslib::{RevisionEntry, RevisionEntryKind::*};
use crate::test_support::{FileSourceFixture, MemoryFileSource};
use crate::FileSourceError::{Io, NotFound};
use super::revision_entries::RevisionEntries;
use super::revision_canonical::revision_canonical;

#[test]
fn walks_every_prefix() {
    let entries: RevisionEntries = [
        (b"d/l".to_vec(), RevisionEntry::new(Link, "l", "d/l")),
        (b"d/f".to_vec(), RevisionEntry::new(File, "f", "d/f")),
        (b"sub".to_vec(), RevisionEntry::new(NestedRepository, "s", "sub")),
    ].into_iter().collect();
    for (label, rel, expected) in [
        ("root", &b""[..], Ok("/repo".into())),
        ("file", &b"d/f"[..], Ok("/repo/d/f".into())),
        ("file prefix", &b"d/f/x"[..], Err(NotFound)),
        ("nested prefix", &b"sub/x"[..], Err(NotFound)),
        ("missing", &b"absent"[..], Err(NotFound)),
    ] {
        assert_eq!(revision_canonical(&entries, Path::new("/repo"), rel, None), expected, "{label}");
    }
    for (label, rel) in [("link", &b"d/l"[..]), ("link prefix", &b"d/l/x"[..])] {
        assert!(matches!(revision_canonical(&entries, Path::new("/repo"), rel, None), Err(Io(_))), "{label}");
    }
    let empty_fixture = FileSourceFixture {
        files: vec![], links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
    };
    let held = MemoryFileSource::from_fixture(Path::new("/repo"), &empty_fixture, None, false);
    let alias_fixture = FileSourceFixture {
        links: vec![("alias".into(), "/repo".into())], dirs: vec!["repo".into()], ..empty_fixture
    };
    let alias_held = MemoryFileSource::from_fixture(Path::new("/"), &alias_fixture, None, false);
    let link = "cannot follow the link d/l at the revision";
    for (root, held, rel, expected) in [
        ("/repo", &held, "", Ok("/repo".into())),
        ("/repo", &held, "d/f", Ok("/repo/d/f".into())),
        ("/repo", &held, "d/l", Err(Io(link.into()))),
        ("/repo", &held, "d/l/x", Err(Io(link.into()))),
        ("/repo", &held, "d/f/x", Err(NotFound)),
        ("/repo", &held, "sub/x", Err(NotFound)),
        ("/repo", &held, "absent", Err(NotFound)),
        ("/alias", &alias_held, "d/f", Ok("/repo/d/f".into())),
        ("/alias", &alias_held, "", Ok("/repo".into())),
        ("/gone", &held, "d/f", Err(NotFound)),
    ] {
        let actual = revision_canonical(&entries, Path::new(root), rel.as_bytes(), Some(held));
        assert_eq!(actual, expected, "{root:?} {rel:?}");
    }
}
