//! `WatchState::handle_change`: one changed file, by what it means.

use std::time::Instant;

use watcher_scope::PathVerdict;
use super::watch_state::WatchState;

impl WatchState {
    /// The fork's `handleChange` for a root-relative file path (see `EventFilter::classify`):
    /// - a source file joins the burst, unless `is_unchanged` says its metadata still matches the index (the event
    ///   is then noise); `on_seen` hears of it first;
    /// - a scope file rebuilds the scope (published to the handle, for `FileWatcher::scope`) and asks for a tree
    ///   refresh and a full rescan, since a scope change has no per-file events (newly excluded files must leave
    ///   the index, newly included ones join it);
    /// - a non-source path that is gone may have been a folder whose files get no events of their own (a recursive
    ///   stream can report only the top of a removed tree), so it asks for a full rescan; one that exists is churn.
    pub(super) fn handle_change(&mut self, rel: &str, created: bool, now: Instant) {
        match self.filter.classify(rel) {
            PathVerdict::Ignored => {}
            PathVerdict::Source => {
                if self.is_unchanged.as_ref().is_some_and(|unchanged| unchanged(rel)) {
                    return;
                }
                if let Some(on_seen) = &self.on_seen {
                    on_seen(rel);
                }
                self.pending.record(rel, created);
                self.schedule_flush(now);
            }
            PathVerdict::ScopeFile => {
                self.filter.rebuild();
                *self.shared.scope.lock().unwrap_or_else(|e| e.into_inner()) = Some(self.filter.scope.clone());
                self.schedule_tree_refresh(now);
                self.pending.request_rescan();
                self.schedule_flush(now);
            }
            PathVerdict::NonSource => {
                if std::fs::symlink_metadata(self.root.join(rel)).is_err() {
                    self.pending.request_rescan();
                    self.schedule_flush(now);
                }
            }
        }
    }
}
