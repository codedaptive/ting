// codechi:test zut
use std::path::Path;

use ::ccvcslib::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

use super::sparse_head_test_support::SparseHead;
use super::sparse_top_of;
use super::SparseTop::{Held, Under, Unknown};

#[test]
fn sparse_top_keeps_known_top_when_left_out_set_is_unread() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("sparse-top-fixture");
    let vcs = SparseHead {
        root: top.clone(),
        tracked_error: Some(VcsError::Unavailable),
        ..Default::default()
    };
    assert_eq!(sparse_top_of(&vcs, &top.join("sub")), Under { top: top.clone(), prefix: "sub/".into(), left_out: None });
}

#[test]
fn sparse_top_resolves_working_copy_prefix_or_fallback() {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("sparse-top-fixture");
    let sub = top.join("sub");
    for (name, root, error, tracked, expected) in [
        ("under top", &sub, None, None, Under { top: top.clone(), prefix: "sub/".into(), left_out: Some(Default::default()) }),
        ("tracked left out under root", &sub, None, Some(vec![TrackedEntry {
            path: "sub/outside/b.rs".into(), kind: RevisionEntryKind::File, state: WorkTreeState::LeftOut,
        }]), Under { top: top.clone(), prefix: "sub/".into(), left_out: Some(["outside/b.rs".to_string()].into()) }),
        ("plain folder", &sub, Some(VcsError::NotAWorkingCopy), None, Held),
        ("unavailable", &sub, Some(VcsError::Unavailable), None, Unknown),
        ("failed", &sub, Some(VcsError::Failed("denied".into())), None, Unknown),
        ("outside top", &top.join("../other"), None, None, Held),
        ("at top", &top, None, None, Under { top: top.clone(), prefix: "".into(), left_out: Some(Default::default()) }),
    ] {
        let vcs = SparseHead { root: sub.join(".."), error, tracked, ..Default::default() };
        assert_eq!(sparse_top_of(&vcs, root), expected, "{name}");
    }
    for (name, checkout_off, checkout_covering, sparse_error, config_error, expected) in [
        ("enabled", false, false, None, None, Under { top: top.clone(), prefix: "sub/".into(), left_out: Some(Default::default()) }),
        ("enabled covering tracked paths", false, true, None, None, Under { top: top.clone(), prefix: "sub/".into(), left_out: Some(Default::default()) }),
        ("disabled", true, false, None, None, Held),
        ("sparse unavailable", false, false, Some(VcsError::Unavailable), None, Unknown),
        ("sparse not working copy", false, false, Some(VcsError::NotAWorkingCopy), None, Held),
        ("config unavailable", true, false, None, Some(VcsError::Unavailable), Unknown),
    ] {
        let vcs = SparseHead { root: top.clone(), checkout_off, checkout_covering, sparse_error, config_error, ..Default::default() };
        assert_eq!(sparse_top_of(&vcs, &sub), expected, "{name}");
    }
}
