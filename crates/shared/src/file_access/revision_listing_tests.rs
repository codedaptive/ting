// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind as K};
use crate::{test_support::TreeVcs, EntryKind::*};
use super::revision_listing::revision_listing;

#[test]
fn lists_distinct_valid_children() {
    let vcs = TreeVcs::new(&[
        (b"d/run", K::ExecutableFile, b""), (b"d/run\npiece", K::File, b""),
        (b"d/bad\xff", K::File, b""), (b"link", K::Link, b"x"), (b"sub", K::NestedRepository, b""),
    ]);
    for (rel, expected) in [
        ("", vec![("d", Directory), ("link", Symlink), ("sub", Other)]),
        ("d", vec![("run", File)]), ("missing", vec![]),
    ] {
        let entries = revision_listing(&vcs, Path::new("/repo"), &Revision("tip".into()), rel).unwrap();
        let actual: Vec<_> = entries.iter().map(|e| (e.name.as_str(), e.kind)).collect();
        assert_eq!(actual, expected, "{rel:?}");
    }
    let calls = vcs.calls.lock().unwrap();
    assert_eq!(calls.iter().filter(|(_, p)| p == "d/run").count(), 1, "deduplicated");
    assert!(!calls.iter().any(|(_, p)| p.contains("tree x") || p.contains('\u{fffd}')), "header and invalid name");
}
