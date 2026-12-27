// codechi:test zut
use std::path::{Path, PathBuf};
use ccvcslib::{RevisionEntry, RevisionEntryKind::*};
use crate::test_support::TreeVcs;
use crate::FileSourceError::*;
use super::revision_entries::RevisionEntries;
use super::revision_read_link::revision_read_link;

#[test]
fn gives_the_link_blob() {
    let mut vcs = TreeVcs::new(&[(b"d/l", Link, b"../t.txt")]);
    let root = Path::new("/repo");
    let entries: RevisionEntries = [
        (b"d/l".to_vec(), RevisionEntry::new(Link, "d/l", "d/l").with_size(Some(8))),
        (b"d/f".to_vec(), RevisionEntry::new(File, "d/f", "d/f").with_size(Some(1))),
        (b"run".to_vec(), RevisionEntry::new(ExecutableFile, "run", "run").with_size(Some(2))),
        (b"sub".to_vec(), RevisionEntry::new(NestedRepository, "sub", "sub")),
        (b"lost".to_vec(), RevisionEntry::new(Link, "missing-blob", "lost").with_size(Some(1))),
    ].into_iter().collect();
    let link = "cannot follow the link d/l at the revision";
    for (rel, follow, expected) in [
        ("d/l", false, Ok(PathBuf::from("../t.txt"))),
        ("d/f", false, Err(NotALink)), ("run", false, Err(NotALink)), ("d", false, Err(NotALink)),
        ("sub", false, Err(NotALink)), ("missing", false, Err(NotFound)),
        ("d/l", true, Err(Io(link.into()))), ("d/f", true, Err(NotADirectory)), ("d", true, Err(NotALink)),
    ] {
        assert_eq!(revision_read_link(&vcs, root, &entries, rel.as_bytes(), follow), expected, "{rel} follow={follow}");
    }
    assert_eq!(*vcs.calls.lock().unwrap(), [("stored_contents_up_to", "d/l@9".into())], "one read bounded by the tree size");
    assert!(matches!(revision_read_link(&vcs, root, &entries, b"lost", false), Err(Io(_))), "blob failure");
    vcs.short_reads = true;
    let short = revision_read_link(&vcs, root, &entries, b"d/l", false);
    assert_eq!(short, Err(Io("no stored contents for d/l".into())), "short blob response");
}
