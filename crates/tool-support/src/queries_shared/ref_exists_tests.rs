// codechi:test zit
use std::path::Path;
use super::{ref_exists, fake_vcs_tests::FakeVcs};
use ::ccvcslib::{Revision, VcsError};

#[test]
fn ref_exists_requires_a_resolved_revision() {
    for (resolution, expected) in [
        (Ok(Some(Revision("object-id".into()))), true),
        (Ok(None), false),
        (Err(VcsError::Unavailable), false),
    ] {
        let vcs = FakeVcs { resolution, ..Default::default() };
        assert_eq!(ref_exists(&vcs, Path::new("/repo"), "main"), expected);
    }
}
