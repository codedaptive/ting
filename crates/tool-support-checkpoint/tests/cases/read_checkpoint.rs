use ::ccvcslib::{PathContent, UncommittedPath};
use ccvcslib::{Revision, VcsError};
use std::path::Path;
use vcs_fake::Repository;
use tool_support_checkpoint::{read_checkpoint, AnswerCheckpoint, Dirty};

fn fake(revision: Result<Revision, VcsError>, dirty: Result<Vec<UncommittedPath>, VcsError>) -> Repository {
    Repository { revision: Some(revision), uncommitted: Some(dirty), ..Default::default() }
}

#[test]
fn trims_head_hashes_dirty_and_passes_root_to_revision_and_uncommitted_paths() {
    let vcs = fake(
        Ok(Revision("  abc123 \n".into())),
        Ok(vec![UncommittedPath {
            path: b"subdir/file.rs".to_vec(),
            content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        }]),
    );
    let root = Path::new("/project/subdir");
    // Input: subdir/file.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(2)),
        AnswerCheckpoint {
            head: Some("abc123".into()),
            dirty: Dirty::Hash("a27117fc13be4e03b11435907b8c6c50e90cb7454b89b8758eee2d1245f793a7".into()),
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
    let vcs = fake(Ok(Revision("  ".into())), Ok(vec![]));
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
    let vcs = fake(Err(VcsError::Unavailable), Err(VcsError::Unavailable));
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
