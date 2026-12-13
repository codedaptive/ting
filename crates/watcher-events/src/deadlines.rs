//! Schedules folder checks, tree refreshes and burst delivery on one clock.

use std::path::Path;
use watcher_bursts::debounce_delay;
use std::time::{Duration, Instant};

use super::watch_state::WatchState;

/// Folder events come in bursts (a `mkdir -p`, a checkout): one walk after the burst covers them all. Short, so a
/// new folder's watch is in place before most writes into it.
const TREE_REFRESH_DELAY: Duration = Duration::from_millis(50);

impl WatchState {
    /// Arms one tree refresh unless one is already armed; file edits never walk the tree.
    pub(super) fn schedule_tree_refresh(&mut self, now: Instant) {
        if self.tree_refresh_at.is_none() && !self.stopped {
            self.tree_refresh_at = Some(now + TREE_REFRESH_DELAY);
        }
    }
}

impl WatchState {
    /// The earliest armed emission, tree refresh or gone check; `None` when nothing is armed (the worker then waits
    /// for an event alone).
    pub fn next_deadline(&self) -> Option<Instant> {
        self.flush_at.into_iter().chain(self.tree_refresh_at).chain(self.gone_checks.values().copied()).min()
    }
}

/// How long after a watched folder reports its own path it is checked: short, since a stream on a deleted folder
/// can spin until closed (Windows re-arms the failing read thousands of times a second); a delay at all, so a burst
/// costs one check.
const GONE_CHECK_DELAY: Duration = Duration::from_millis(200);
impl WatchState {
    /// The fork's `armGoneCheck`: one check per folder per burst, for the root or a folder with its own watch.
    pub(super) fn arm_gone_check(&mut self, dir: &Path, now: Instant) {
        if self.stopped || self.gone_checks.contains_key(dir) {
            return;
        }
        if dir != self.root && !self.watched.contains_key(dir) {
            return;
        }
        self.gone_checks.insert(dir.to_path_buf(), now + GONE_CHECK_DELAY);
    }
}

impl WatchState {
    /// Moves the emission to `debounce_delay` after `now`: each event pushes it back (trailing edge), so a burst is
    /// emitted once, after it goes quiet.
    pub(super) fn schedule_flush(&mut self, now: Instant) {
        self.flush_at = Some(now + debounce_delay(self.pending.path_count(), self.debounce));
    }
}
