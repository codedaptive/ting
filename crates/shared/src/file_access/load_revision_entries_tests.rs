// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::test_support::TreeVcs;
use super::load_revision_entries::load_revision_entries;

#[test]
fn entries_are_keyed_by_raw_path() {
    let vcs = TreeVcs::new(&[(b"normal", File, b"abc"), (b"bad\xff", Link, b"x")]);
    let entries = load_revision_entries(&vcs, Path::new("/repo"), &Revision("tip".into())).unwrap();
    for (label, key, kind, size) in [
        ("file", &b"normal"[..], File, Some(3)),
        ("raw name", &b"bad\xff"[..], Link, Some(1)),
    ] {
        let entry = entries.get(key).unwrap_or_else(|| panic!("{label}"));
        assert_eq!((entry.kind(), entry.size(), entry.path_bytes()), (kind, size, key), "{label}");
    }
    assert_eq!(entries.len(), 2);
    assert_eq!(*vcs.calls.lock().unwrap(), [("files_at_revision", String::new())]);
}
