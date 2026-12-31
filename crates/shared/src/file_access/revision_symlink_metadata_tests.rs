// codechi:test zut
use ccvcslib::{RevisionEntry, RevisionEntryKind::*};
use crate::{EntryKind, FileSourceError::*};
use super::revision_entries::RevisionEntries;
use super::revision_symlink_metadata::revision_symlink_metadata;

#[test]
fn describes_without_following() {
    let entries: RevisionEntries = [
        (b"d/l".to_vec(), RevisionEntry::new(Link, "a", "d/l").with_size(Some(8))),
        (b"d/f".to_vec(), RevisionEntry::new(File, "b", "d/f").with_size(Some(3))),
        (b"run".to_vec(), RevisionEntry::new(ExecutableFile, "c", "run").with_size(Some(2))),
        (b"sub".to_vec(), RevisionEntry::new(NestedRepository, "d", "sub")),
    ].into_iter().collect();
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
        let actual = revision_symlink_metadata(&entries, rel.as_bytes(), follow).map(|m| {
            assert_eq!((m.modified_at, m.identity), (None, None), "{rel}: no time or identity at a revision");
            (m.kind, m.size)
        });
        assert_eq!(actual, expected, "{rel} follow={follow}");
    }
}

#[test]
fn uses_tree_sizes_without_reading_contents() {
    use std::path::Path;
    use crate::{FileSource, RevisionFileSource, test_support::TreeVcs};

    let root = Path::new("/repo");
    let vcs = TreeVcs::new(&[(b"d/l", Link, b"abcdefgh"), (b"d/f", File, b"abc"), (b"run", ExecutableFile, b"go")]);
    let tip = ccvcslib::Revision("tip".into());
    let source = RevisionFileSource::new(&vcs, root, Some(&tip), None);
    for (rel, size) in [("d/l", 8), ("d/f", 3), ("run", 2)] {
        assert_eq!(source.symlink_metadata(&root.join(rel)).map(|m| m.size), Ok(size), "{rel}");
        assert_eq!(*vcs.calls.lock().unwrap(), [("files_at_revision", String::new())], "{rel}");
    }
}
