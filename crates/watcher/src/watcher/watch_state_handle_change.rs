use std::time::Instant;

use super::path_verdict::PathVerdict;
use super::watch_state::WatchState;

impl WatchState {
    pub(super) fn handle_change(&mut self, rel: &str, created: bool, now: Instant) {
        match self.filter.classify(rel) {
            PathVerdict::NonSource if std::fs::symlink_metadata(self.root.join(rel)).is_err() => {
                self.pending.full_rescan = true;
                self.schedule_flush(now);
            }
            PathVerdict::Ignored => {}
            PathVerdict::NonSource if !self.is_recorded.as_ref().is_some_and(|recorded| recorded(rel)) => {}
            PathVerdict::Source | PathVerdict::NonSource => {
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
                self.pending.full_rescan = true;
                self.schedule_flush(now);
            }
        }
    }
}
