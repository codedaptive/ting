//! `read_checkpoint`: the checkpoint without a wait (fork 4fdda779 checkpoint.ts:266-271, :249-263).

use std::path::Path;

use ::repo_state::Vcs;

use crate::read_dirty::read_dirty;
use crate::AnswerCheckpoint;

/// head is the trimmed revision of `root`, `None` when vcs fails or answers blank; `dirty` is the hash of the
/// uncommitted changes under `root` (`read_dirty`). `measure_pending` gives `pending`.
pub fn read_checkpoint(
    root: &Path,
    vcs: &dyn Vcs,
    measure_pending: impl FnOnce() -> Option<usize>,
) -> AnswerCheckpoint {
    let pending = measure_pending();
    let head =
        vcs.revision(root).ok().map(|revision| revision.0.trim().to_string()).filter(|head| !head.is_empty());
    AnswerCheckpoint {
        head,
        dirty: read_dirty(root, vcs),
        pending,
        fresh: pending == Some(0),
        waited_ms: 0,
        timed_out: false,
        sync_error: None,
    }
}
