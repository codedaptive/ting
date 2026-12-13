//! `raced_fresh_wait`: tool-support's bounded fresh wait with each sync raced against the time left (fork 4fdda779
//! src/extensions/host/fresh/checkpoint.ts:332-376, waitForFreshTracked).

use super::fresh_outcome::FreshOutcome;
use ::server_core::protocol::FreshSyncRace;
use ::tool_support::checkpoint::wait_for_fresh;
use std::time::Duration;

/// `::tool_support::checkpoint::wait_for_fresh` with each sync raced through `race` against the time left that the
/// wait passes it. A race that is `Done` gives the wait its answer, so a contended lock or files still pending poll
/// and go again and a failed sync ends the wait with its error; a race `StillRunning` took the time left, so the
/// wait ends timed out, with that sync's receiver in `settled`. Time comes only from `clock_ms` and passes only
/// through `sleep_ms`.
pub fn raced_fresh_wait(
    measure: &mut dyn FnMut() -> Option<usize>,
    race: &mut dyn FnMut(Duration) -> FreshSyncRace,
    timeout_ms: u64,
    poll_ms: u64,
    clock_ms: &dyn Fn() -> u64,
    sleep_ms: &mut dyn FnMut(u64),
) -> FreshOutcome {
    let mut settled = None;
    let wait = wait_for_fresh(
        measure,
        Some(&mut |left: Duration| match race(left) {
            FreshSyncRace::Done(answer) => answer,
            FreshSyncRace::StillRunning(receiver) => {
                settled = Some(receiver);
                Ok(0)
            }
        }),
        timeout_ms,
        poll_ms,
        clock_ms,
        sleep_ms,
    );
    FreshOutcome { wait, settled }
}
