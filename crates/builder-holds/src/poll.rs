use crate::hold::{Hold, HoldKey, HoldPhase};
use crate::service_shared::ServiceShared;
use builder_folder::{is_rebuild_in_progress_in, read_writer_lock_in};
use builder_protocol::{BuilderFreshness, BuilderPush, BuilderToServer};
use builder_queue::JobKind;
use ccsrv_lock::lockfile::is_process_alive;
use host_lock_writer::WRITER_LOCK_FILE;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Every `poll` until `stop`, one `poll_tick`, its pushes sent as `freshness` with the lock released, each naming its
/// hold's folder (None, left off the line, for the default folder). The watcher
/// has no event for "the pending set changed", so its state is polled, as in the fork.
pub fn poll_holds(shared: Arc<ServiceShared>) {
    let poll = shared.options.timing.poll;
    loop {
        let now = Instant::now();
        for (state, folder) in poll_tick(&shared, now) {
            (shared.options.send)(&BuilderToServer::Push(BuilderPush::Freshness { state, folder }));
        }
        let next_tick = now + poll;
        let mut state = shared.lock();
        while !state.stopping && Instant::now() < next_tick {
            state = shared.wait(state, next_tick.saturating_duration_since(Instant::now()));
        }
        if state.stopping {
            return;
        }
    }
}

/// Reads each open hold's watcher state and returns the ones that differ from the last pushed, each with its hold's
/// folder (recorded as pushed; the caller sends them), so an unchanged state goes out once. A hold whose `writer.pid`
/// (its folder's) another process owns, or whose root a rebuild holds in that folder, is tried again once its
/// `next_try` is at or before `now`: while a rebuild holds the root (`is_rebuild_in_progress_in`: another live
/// process's `rebuild.pid`) or the owner lives, the next try is `own_retry`
/// later and no job is queued, so `builder.log` does not fill with retries; otherwise its `open` is queued again. A
/// hold still opening, failed or released is skipped.
pub(crate) fn poll_tick(shared: &ServiceShared, now: Instant) -> Vec<(BuilderFreshness, Option<String>)> {
    let own_retry = shared.options.timing.own_retry;
    let mut state = shared.lock();
    let (mut pushes, mut opens) = (Vec::new(), Vec::new());
    for (key, hold) in state.holds.iter_mut().filter(|(_, hold)| !hold.closed) {
        match hold.phase {
            HoldPhase::Opening | HoldPhase::Failed(_) => continue,
            HoldPhase::Foreign { next_try } if now >= next_try => {
                if is_rebuild_in_progress_in(Path::new(&key.root), key.folder.as_deref()) || other_writer_lives(key) {
                    hold.phase = HoldPhase::Foreign { next_try: now + own_retry };
                } else {
                    hold.phase = HoldPhase::Opening;
                    hold.caught_up = false;
                    opens.push(key.clone());
                    continue;
                }
            }
            HoldPhase::Held | HoldPhase::Foreign { .. } => {}
        }
        let fresh = freshness_of(&key.root, hold);
        if hold.last_pushed.as_ref() != Some(&fresh) {
            hold.last_pushed = Some(fresh.clone());
            pushes.push((fresh, key.folder.clone()));
        }
    }
    let mut failed = Vec::new();
    for key in opens {
        if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
            failed.push(format!("could not take over {}: {e}", key.root));
            if let Some(hold) = state.holds.get_mut(&key) {
                hold.phase = HoldPhase::Foreign { next_try: now + own_retry };
                hold.caught_up = true;
            }
        }
    }
    drop(state);
    shared.notify();
    failed.iter().for_each(|line| shared.log(line));
    pushes
}

/// Whether `writer.pid` of `key`'s root in its folder names another live process.
fn other_writer_lives(key: &HoldKey) -> bool {
    read_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE)
        .is_some_and(|holder| holder.pid != std::process::id() && is_process_alive(holder.pid))
}

/// The fork's `freshnessOf`: the hold's watcher state, root named by `key`. A hold with no watcher (another process
/// owns the root, or watching is off) is not watching and has nothing pending.
pub fn freshness_of(key: &str, hold: &Hold) -> BuilderFreshness {
    let watch = hold.watch.as_ref();
    BuilderFreshness {
        root: key.to_string(),
        watching: watch.is_some_and(|w| w.is_active()),
        degraded_reason: watch.and_then(|w| w.degraded_reason()),
        recovering: watch.is_some_and(|w| w.is_recovering_from_lock()),
        pending_files: watch.map(|w| w.pending_files().into_iter().map(|file| file.path).collect()).unwrap_or_default(),
    }
}
