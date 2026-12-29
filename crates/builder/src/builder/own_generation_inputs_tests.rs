// codechi:test zut
use std::path::Path;

use super::own_generation_inputs::own_generation_inputs;
use ::repo_state::{fake_vcs::FakeVcs, RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn own_generation_inputs_requires_readable_sparse_membership() {
    for (row, sparse, should_fail) in [
        ("sparse with unreadable top", Ok(true), true),
        ("unknown sparseness", Err(VcsError::Failed("sparse failed".into())), true),
        ("whole folder", Ok(false), false),
    ] {
        let vcs = FakeVcs {
            shared_store: Box::new(|root| Ok(root.join(".git"))),
            working_copy_root: Box::new(|_| Err(VcsError::Failed("top failed".into()))),
            is_sparse: Box::new(move |_| sparse.clone()),
            ..FakeVcs::default()
        };
        let result = own_generation_inputs(&vcs, Path::new("/own-generation-inputs-zut"));
        if should_fail {
            assert!(result.is_err(), "{row}");
        } else {
            assert!(result.is_ok_and(|inputs| inputs.sparse_membership.is_none()), "{row}");
        }
    }
}

#[test]
fn own_generation_inputs_rejects_unreadable_sparse_patterns() {
    let vcs = FakeVcs {
        shared_store: Box::new(|root| Ok(root.join(".git"))),
        working_copy_root: Box::new(|root| Ok(root.to_path_buf())),
        is_sparse: Box::new(|_| Ok(true)),
        dirty_paths: Box::new(|_| Ok(vec![])),
        tracked_entries: Box::new(|_| Ok(vec![TrackedEntry {
            path: "outside.rs".into(),
            kind: RevisionEntryKind::File,
            state: WorkTreeState::LeftOut,
        }])),
        ..FakeVcs::default()
    };
    assert!(own_generation_inputs(&vcs, Path::new("/own-generation-inputs-zut")).is_err());
}
