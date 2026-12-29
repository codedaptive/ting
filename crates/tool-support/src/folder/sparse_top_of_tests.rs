// codechi:test zut
use std::path::Path;

use ::ccvcslib::VcsError;

use super::sparse_head_test_support::SparseHead;
use super::sparse_top_of;
use super::SparseTop::{Held, Under, Unknown};

#[test]
fn sparse_top_resolves_working_copy_prefix_or_fallback() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("sparse-top-fixture");
    let sub = top.join("sub");
    for (name, root, error, expected) in [
        ("under top", &sub, None, Under { top: top.clone(), prefix: "sub/".into() }),
        ("plain folder", &sub, Some(VcsError::NotAWorkingCopy), Held),
        ("unavailable", &sub, Some(VcsError::Unavailable), Unknown),
        ("failed", &sub, Some(VcsError::Failed("denied".into())), Unknown),
        ("outside top", &top.join("../other"), None, Held),
        ("at top", &top, None, Under { top: top.clone(), prefix: "".into() }),
    ] {
        let vcs = SparseHead { root: sub.join(".."), error, ..Default::default() };
        assert_eq!(sparse_top_of(&vcs, root), expected, "{name}");
    }
    for (name, checkout_off, checkout_covering, sparse_error, config_error, expected) in [
        ("enabled", false, false, None, None, Under { top: top.clone(), prefix: "sub/".into() }),
        ("enabled covering tracked paths", false, true, None, None, Under { top: top.clone(), prefix: "sub/".into() }),
        ("disabled", true, false, None, None, Held),
        ("sparse unavailable", false, false, Some(VcsError::Unavailable), None, Unknown),
        ("sparse not working copy", false, false, Some(VcsError::NotAWorkingCopy), None, Held),
        ("config unavailable", true, false, None, Some(VcsError::Unavailable), Unknown),
    ] {
        let vcs = SparseHead { root: top.clone(), checkout_off, checkout_covering, sparse_error, config_error, ..Default::default() };
        assert_eq!(sparse_top_of(&vcs, &sub), expected, "{name}");
    }
}
