//! One housekeeping pass of the machine server (fork 4fdda779 teardown.ts:504-506, :513-525, :533-537).

use ::server_core_projects::projects::OpenProjects;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

/// Releases (`OpenProjects::release`, which tells the release hook) each root `projects` holds whose directory or
/// index file (`store::location::database_path`) is gone, one at a time, then runs `after_pass` once; a panic in
/// `after_pass` ends the hook, not the pass, so the timer that runs the pass keeps running. Release only: the
/// fork's registry sweep, which deletes the indexes of removed worktrees, is the index builder's and is not run
/// here (the fork skips it with `releaseOnly`, teardown.ts:534).
pub fn run_housekeeping_pass(projects: &OpenProjects, after_pass: Option<&dyn Fn()>) {
    for root in projects.roots() {
        if index_vanished(&root) {
            projects.release(&root);
        }
    }
    if let Some(after_pass) = after_pass {
        // The hook is best-effort, as the fork's try around `afterPass` (teardown.ts:536): the pass is done either
        // way, and the panic has already been reported on stderr by the panic hook.
        let _ = catch_unwind(AssertUnwindSafe(after_pass));
    }
}

/// Whether the index `root` was opened from is gone: another process deleted it, `git worktree remove` took the
/// directory, or it was removed by hand.
fn index_vanished(root: &Path) -> bool {
    !root.exists() || !::store::location::database_path(root).exists()
}
