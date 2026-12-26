// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::test_support::TreeVcs;
use super::revision_kind::revision_kind;

#[test]
fn kinds() {
    let vcs = TreeVcs::new(&[(b"d/l", Link, b"x"), (b"repo", NestedRepository, b"")]);
    let kind = |rel| revision_kind(&vcs, Path::new("/repo"), &Revision("tip".into()), rel);
    assert_eq!(kind(""), Ok(Some(Folder)), "root");
    assert!(vcs.calls.lock().unwrap().is_empty(), "root needs no lookup");
    for (rel, expected) in [("d", Some(Folder)), ("d/l", Some(Link)), ("repo", Some(NestedRepository)), ("x", None)] {
        assert_eq!(kind(rel), Ok(expected), "{rel}");
    }
}
