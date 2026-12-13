use crate::fake_vcs::FakeVcs;
use ::ccvcslib::{Revision, VcsError};
use std::path::Path;
use tool_support_diff::ref_exists;

#[test]
fn ref_exists_requires_a_resolved_revision() {
    for (resolution, expected) in
        [(Ok(Some(Revision("object-id".into()))), true), (Ok(None), false), (Err(VcsError::Unavailable), false)]
    {
        let vcs = FakeVcs { resolution, ..Default::default() };
        assert_eq!(ref_exists(&vcs, Path::new("/repo"), "main"), expected);
    }
}
