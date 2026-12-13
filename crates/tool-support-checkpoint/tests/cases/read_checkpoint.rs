use ccvcslib::{Vcs, VcsError};
use std::path::Path;
use vcs_fake::Repository;
use vcs_steps::Step;
use tool_support_checkpoint::{read_checkpoint, AnswerCheckpoint, Dirty};

fn project() -> Repository {
    let vcs = Repository::default();
    vcs.make_repository(Path::new("/project")).unwrap();
    vcs
}

#[test]
fn reads_head_hashes_dirty_and_passes_root_to_revision_and_uncommitted_paths() {
    let vcs = project();
    let top = Path::new("/project");
    let head = vcs.commit_index(top, "a", "a@b", "first").unwrap();
    vcs.apply(top, Step::Write("subdir/file.rs", "a")).unwrap();
    vcs.calls.borrow_mut().clear();
    let root = Path::new("/project/subdir");
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(2)),
        AnswerCheckpoint {
            head: Some(head.0),
            dirty: Dirty::Hash("906feeba9ad89118897021a7565143efd8a47287386df1d75198105d0501b79f".into()),
            pending: Some(2),
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
    let calls = vcs.calls.borrow();
    assert_eq!(calls.len(), 2);
    assert!(calls.contains(&("revision", root.into())));
    assert!(calls.contains(&("uncommitted_paths", root.into())));
}

#[test]
fn empty_head_and_clean_paths_with_zero_pending_are_fresh() {
    let vcs = project();
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: Some(0),
            fresh: true,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}

#[test]
fn vcs_failures_and_unknown_pending_default_to_none_and_not_fresh() {
    let vcs = project();
    for method in ["revision", "uncommitted_paths"] {
        vcs.apply(Path::new("/project"), Step::Fail(method, VcsError::Unavailable)).unwrap();
    }
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || None),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: None,
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}

#[path = "read_checkpoint_dirty_paths.rs"]
mod dirty_paths;
