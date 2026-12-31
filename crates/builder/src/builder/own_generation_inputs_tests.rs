// codechi:test zut
use std::path::Path;

use super::own_generation_inputs::own_generation_inputs;
use ::repo_state::{fake_vcs::FakeVcs, RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

fn whole_folder() -> FakeVcs {
    FakeVcs {
        shared_store: Box::new(|root| Ok(root.join(".git"))),
        working_copy_root: Box::new(|root| Ok(root.to_path_buf())),
        is_sparse: Box::new(|_| Ok(false)),
        ignore_rule_files: Box::new(|_| Ok(vec![])),
        ignore_rule_files_by_role: Box::new(|_| Ok(vec![])),
        ..FakeVcs::default()
    }
}

#[test]
fn own_generation_inputs_requires_readable_sparse_membership() {
    for (row, vcs, should_fail) in [
        ("sparse with unreadable top", FakeVcs {
            is_sparse: Box::new(|_| Ok(true)),
            working_copy_root: Box::new(|_| Err(VcsError::Failed("top failed".into()))),
            ..whole_folder()
        }, true),
        ("unknown sparseness", FakeVcs {
            is_sparse: Box::new(|_| Err(VcsError::Failed("sparse failed".into()))),
            ..whole_folder()
        }, true),
        ("whole folder", whole_folder(), false),
        ("whole folder with unreadable scope", FakeVcs {
            ignore_rule_files: Box::new(|_| Err(VcsError::Unavailable)),
            ..whole_folder()
        }, true),
    ] {
        let result = own_generation_inputs(&vcs, Path::new("/own-generation-inputs-zut"));
        if should_fail {
            assert!(result.is_err(), "{row}");
        } else {
            assert!(result.is_ok_and(|inputs| {
                inputs.sparse_membership.is_none() && !inputs.scope_digest.is_empty()
            }), "{row}");
        }
    }
}

#[test]
fn own_generation_inputs_rejects_unreadable_sparse_patterns() {
    let vcs = FakeVcs {
        is_sparse: Box::new(|_| Ok(true)),
        dirty_paths: Box::new(|_| Ok(vec![])),
        tracked_entries: Box::new(|_| Ok(vec![TrackedEntry {
            path: "outside.rs".into(),
            kind: RevisionEntryKind::File,
            state: WorkTreeState::LeftOut,
        }])),
        ..whole_folder()
    };
    assert!(own_generation_inputs(&vcs, Path::new("/own-generation-inputs-zut")).is_err());
}
