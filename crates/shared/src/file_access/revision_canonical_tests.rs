// codechi:test zut
use std::path::Path;
use ccvcslib::{Revision, RevisionEntryKind::*};
use crate::{test_support::TreeVcs, FileSourceError::*};
use super::revision_canonical::revision_canonical;

#[test]
fn walks_every_prefix() {
    let vcs = TreeVcs::new(&[(b"d/l", Link, b"x"), (b"d/f", File, b""), (b"sub", NestedRepository, b"")]);
    let link = "cannot follow the link d/l at the revision";
    for (rel, expected) in [
        ("", Ok("/repo".into())), ("d/f", Ok("/repo/d/f".into())), ("d/l", Err(Io(link.into()))),
        ("d/l/x", Err(Io(link.into()))), ("d/f/x", Err(NotFound)), ("sub/x", Err(NotFound)), ("absent", Err(NotFound)),
    ] {
        let actual = revision_canonical(&vcs, Path::new("/repo"), &Revision("tip".into()), rel);
        assert_eq!(actual, expected, "{rel:?}");
    }
}
