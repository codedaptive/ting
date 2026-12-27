// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::test_support::{FileSourceFixture, MemoryFileSource, TreeVcs};
use crate::{EntryKind, FileSourceError::*, RevisionFileSource};
use super::revision_symlink_metadata::revision_symlink_metadata;

#[test]
fn describes_without_following() {
    let vcs = TreeVcs::new(&[
        (b"d/l", Link, b"../t.txt"), (b"d/f", File, b"abc"), (b"run", ExecutableFile, b"go"), (b"sub", NestedRepository, b""),
    ]);
    let root = Path::new("/repo");
    let tip = Revision("tip".into());
    let held = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    let source = RevisionFileSource { root, vcs: &vcs, revision: Some(&tip), is_held: &|_| false, held: &held };
    let link = "cannot follow the link d/l at the revision";
    for (rel, follow, expected) in [
        ("d/l", false, Ok((EntryKind::Symlink, 8))),
        ("d/f", false, Ok((EntryKind::File, 3))),
        ("run", false, Ok((EntryKind::File, 2))),
        ("d", false, Ok((EntryKind::Directory, 0))),
        ("sub", false, Err(NotAFile)),
        ("missing", false, Err(NotFound)),
        ("d", true, Ok((EntryKind::Directory, 0))),
        ("d/l", true, Err(Io(link.into()))),
        ("d/f", true, Err(NotADirectory)),
    ] {
        vcs.calls.lock().unwrap().clear();
        let actual = revision_symlink_metadata(&source, rel, follow).map(|m| {
            assert_eq!((m.modified_at, m.identity), (None, None), "{rel}: no time or identity at a revision");
            (m.kind, m.size)
        });
        assert_eq!(actual, expected, "{rel} follow={follow}");
        if !follow && matches!(rel, "d/l" | "d/f" | "run") {
            assert_eq!(*vcs.calls.lock().unwrap(), [
                ("tree_entry", rel.into()), ("stored_file_size", rel.into()),
            ], "{rel}");
        }
    }
    let absent = RevisionFileSource { revision: None, ..source };
    assert_eq!(revision_symlink_metadata(&absent, "d/l", false), Err(NotFound), "no revision");
}
