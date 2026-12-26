// codechi:test zut
use std::path::{Path, PathBuf};
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::test_support::{FileSourceFixture, MemoryFileSource, TreeVcs};
use crate::{FileSourceError::*, RevisionFileSource};
use super::revision_read_link::revision_read_link;

#[test]
fn gives_the_link_blob() {
    let vcs = TreeVcs::new(&[
        (b"d/l", Link, b"../t.txt"), (b"d/f", File, b"x"), (b"run", ExecutableFile, b"go"), (b"sub", NestedRepository, b""),
    ]);
    let root = Path::new("/repo");
    let tip = Revision("tip".into());
    let held = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    let source = RevisionFileSource { root, vcs: &vcs, revision: Some(&tip), is_held: &|_| false, held: &held };
    let link = "cannot follow the link d/l at the revision";
    for (rel, follow, expected) in [
        ("d/l", false, Ok(PathBuf::from("../t.txt"))),
        ("d/f", false, Err(NotALink)), ("run", false, Err(NotALink)), ("d", false, Err(NotALink)),
        ("sub", false, Err(NotALink)), ("missing", false, Err(NotFound)),
        ("d/l", true, Err(Io(link.into()))), ("d/f", true, Err(NotADirectory)), ("d", true, Err(NotALink)),
    ] {
        assert_eq!(revision_read_link(&source, rel, follow), expected, "{rel} follow={follow}");
    }
    let absent = RevisionFileSource { revision: None, ..source };
    assert_eq!(revision_read_link(&absent, "d/l", false), Err(NotFound), "no revision");
}
