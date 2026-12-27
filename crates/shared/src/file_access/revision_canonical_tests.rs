// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::{test_support::{FileSourceFixture, MemoryFileSource, TreeVcs}, FileSourceError::*};
use super::revision_canonical::revision_canonical;

#[test]
fn walks_every_prefix() {
    let vcs = TreeVcs::new(&[(b"d/l", Link, b"x"), (b"d/f", File, b""), (b"sub", NestedRepository, b"")]);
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
        let actual = revision_canonical(&vcs, Path::new(root), &Revision("tip".into()), rel, held);
        assert_eq!(actual, expected, "{root:?} {rel:?}");
    }
}
