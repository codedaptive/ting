//! `WatchState::tick`: run whatever is due.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use shared_git::default_vcs;
use ccvcslib::Vcs;

use super::degrade_reasons::root_gone_reason;
use super::watch_state::WatchState;

/// Longest the watcher holds bursts for one git operation. git removes its lock when the command ends; a lock left
/// behind by a crashed git is outlasted once, after which bursts go through until an emission finds no lock.
const MAX_GIT_QUIET: Duration = Duration::from_secs(60);

impl WatchState {
    /// In order: a due tree refresh (then a full rescan, since a new folder can hold files written before its watch
    /// was in place); due gone checks (the root gone degrades; a linked folder whose link no longer leads to the
    /// folder it watched is closed and the tree re-read); a due emission, held one more debounce at a time while a
    /// git operation is in progress, so a checkout or merge arrives as one change set. The hold for a lock lasts at
    /// most `MAX_GIT_QUIET` from when it began; the clock restarts only once an emission finds no lock.
    pub fn tick(&mut self, now: Instant) {
        if self.tree_refresh_at.is_some_and(|at| at <= now) {
            self.tree_refresh_at = None;
            self.refresh_tree();
            self.pending.request_rescan();
            self.schedule_flush(now);
        }
        let due: Vec<PathBuf> = self.gone_checks.iter().filter(|(_, at)| **at <= now).map(|(d, _)| d.clone()).collect();
        for dir in due {
            self.gone_checks.remove(&dir);
            if dir == self.root {
                if !self.root.is_dir() {
                    self.degrade(&root_gone_reason());
                }
            } else if std::fs::canonicalize(&dir).ok().as_ref() != self.watched.get(&dir) {
                self.unwatch_dir(&dir);
                self.schedule_tree_refresh(now);
            }
        }
        if self.stopped || !self.flush_at.is_some_and(|at| at <= now) {
            return;
        }
        if default_vcs().mid_rewrite(&self.root).unwrap_or(false) {
            let since = *self.quiet_since.get_or_insert(now);
            if now.duration_since(since) < MAX_GIT_QUIET {
                self.flush_at = Some(now + self.debounce);
                return;
            }
        } else {
            self.quiet_since = None;
        }
        self.flush_at = None;
        self.flush();
    }
}
