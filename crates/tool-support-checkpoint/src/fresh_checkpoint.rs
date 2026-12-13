//! `fresh_checkpoint`: the `fresh: true` wait on an open project, run before the tool answers (fork 4fdda779
//! src/mcp/tools.ts:3737-3746).

use std::time::{Duration, Instant};

use server_core::projects::ProjectHandle;
use server_core::protocol::FreshSync;
use shared::git::default_vcs;

use crate::synced_fresh_wait::synced_fresh_wait;
use crate::{checkpoint_of_wait, measure_pending, resolve_fresh_timeout_ms, AnswerCheckpoint};
use tool_support_project::IndexedProject;

/// The fork's pause between sync rounds while files stay pending (checkpoint.ts:52).
const POLL_MS: u64 = 250;

/// `synced_fresh_wait` over the project's pending count, each sync of the project root going through
/// `FreshSync::sync_within` with the time left, bounded by `CCTING_FRESH_TIMEOUT_MS` on the wall clock for a
/// handle that races its sync; with no handle it only measures, as a read-only session.
pub fn fresh_checkpoint(project: &IndexedProject, fresh_sync: Option<&dyn FreshSync>) -> AnswerCheckpoint {
    let root = ProjectHandle::root(project);
    let started = Instant::now();
    let wait = synced_fresh_wait(
        root,
        &mut || measure_pending(project),
        fresh_sync,
        resolve_fresh_timeout_ms(std::env::var("CCTING_FRESH_TIMEOUT_MS").ok().as_deref()),
        POLL_MS,
        &|| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        &mut |ms| std::thread::sleep(Duration::from_millis(ms)),
    );
    checkpoint_of_wait(root, &default_vcs(), wait)
}
