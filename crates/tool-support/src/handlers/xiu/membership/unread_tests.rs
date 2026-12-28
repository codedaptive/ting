// codechi:test zut
use super::unread::unread_with;
use crate::folder::{sparse_head_test_support::SparseHead, sparse_top_of};
use crate::handlers::xiu::Unread::{LeftOut, Unknown};
use ::ccvcslib::VcsError;
use std::path::Path;

#[test]
fn unread_classifies_sparse_membership() {
    let root = Path::new("/repo");
    let rows = [
        ("flat held", false, None, "held/a.rs", None),
        ("flat left", false, None, "left/a.rs", Some(LeftOut)),
        ("flat faulty", false, None, "faulty/a.rs", Some(Unknown)),
        ("flat unavailable", false, Some(VcsError::Unavailable), "a.rs", Some(Unknown)),
        ("flat failed", false, Some(VcsError::Failed("failed".into())), "a.rs", Some(Unknown)),
        ("flat plain", false, Some(VcsError::NotAWorkingCopy), "a.rs", None),
        ("layered left", true, None, "left/a.rs", None),
        ("layered faulty", true, None, "faulty/a.rs", Some(Unknown)),
        ("layered unavailable", true, Some(VcsError::Unavailable), "a.rs", Some(Unknown)),
    ];
    for (name, has_base, error, path, expected) in rows {
        let vcs = SparseHead { root: root.to_path_buf(), error, ..Default::default() };
        let top = sparse_top_of(&vcs, root);
        assert_eq!(unread_with(&vcs, has_base, &top, path), expected, "{name}");
    }
}
