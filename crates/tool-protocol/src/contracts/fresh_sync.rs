//! Whole-root, deadline and path cases of the FreshSync contract.

use crate::{FreshSync, FreshSyncError, FreshSyncRace, PathsSync};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

type Answer = Result<usize, FreshSyncError>;

/// A repeatable service returns the same count or error for each way of waiting for a prompt reply.
pub fn immediate(sync: &dyn FreshSync, root: &Path, expected: Answer) {
    sync.hold(root);
    assert_eq!(sync.sync_now(root), expected);
    let bound = Duration::from_secs(30);
    assert_eq!(sync.sync_within(root, bound), expected);
    done(sync, root, bound, expected);
}

/// A completed race preserves the answer at the supplied bound.
pub fn done(sync: &dyn FreshSync, root: &Path, bound: Duration, expected: Answer) {
    let FreshSyncRace::Done(answer) = sync.sync_racing(root, bound) else {
        panic!("the sync did not finish by the bound");
    };
    assert_eq!(answer, expected);
}

/// An unfinished race yields an empty connected receiver for the original job.
pub fn pending(sync: &dyn FreshSync, root: &Path, bound: Duration) -> Receiver<Answer> {
    let FreshSyncRace::StillRunning(answer) = sync.sync_racing(root, bound) else {
        panic!("a pending sync has no answer at the bound");
    };
    assert_eq!(answer.try_recv(), Err(TryRecvError::Empty));
    answer
}

/// Check the entire path response including refusal reasons, changed count and errors.
pub fn paths(sync: &dyn FreshSync, root: &Path, paths: &[String], expected: Result<PathsSync, FreshSyncError>) {
    assert_eq!(sync.sync_paths(root, paths), expected);
}
