use std::path::Path;
use std::time::{Duration, Instant};

use crate::catch_up_ends::catch_up_ends;

/// How long `wait_for_catch_up` polls before it fails the test. It only stops a catch-up that never ends well (a
/// builder fault, or a failure no retry follows) from hanging the run, and it measures nothing: a live catch-up on a
/// busy machine, retries included, is waited for up to this guard. No end line means the job has not
/// ended (still running, never queued, or the builder died): the builder writes an end line when `run_job` returns,
/// whatever its outcome (`crates/builder/src/builder/run_jobs.rs`).
const HANG_GUARD: Duration = Duration::from_secs(300);

/// The pause between two reads of the builder's log.
const POLL: Duration = Duration::from_millis(20);

/// How many of the log's last lines the failure shows.
const SHOWN_LINES: usize = 20;

/// Waits until the builder whose state folder is `state` has recorded an `ok` catch-up end on `root` after the first
/// `before` ends (`catch_up_ends(..).len()`, read before the call that holds the root). Panics past `HANG_GUARD`
/// without one, naming the root, the reasons of the `failed` ends after the call, the state folder and the log's last
/// lines.
pub(crate) fn wait_for_catch_up(state: &Path, root: &Path, before: usize) {
    let deadline = Instant::now() + HANG_GUARD;
    loop {
        let ends = catch_up_ends(state, root);
        let after = ends.get(before..).unwrap_or_default();
        if after.iter().any(Result::is_ok) {
            return;
        }
        if Instant::now() >= deadline {
            let failed: Vec<&str> = after.iter().filter_map(|end| end.as_ref().err()).map(String::as_str).collect();
            panic!(
                "no catch-up of {} ended ok within {HANG_GUARD:?} (ends before the call: {before}; failed ends after it: {failed:?}); state {}; builder.log ends:\n{}",
                root.display(),
                state.display(),
                log_tail(state)
            );
        }
        std::thread::sleep(POLL);
    }
}

/// The last `SHOWN_LINES` lines of `<state>/builder.log`, for a failure message.
fn log_tail(state: &Path) -> String {
    let log = std::fs::read_to_string(state.join("builder.log")).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    lines[lines.len().saturating_sub(SHOWN_LINES)..].join("\n")
}
