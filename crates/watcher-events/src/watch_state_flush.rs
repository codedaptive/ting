//! `WatchState::flush`: emit the burst.

use super::watch_state::WatchState;

impl WatchState {
    /// Hands the pending burst to `on_change` as one `ChangeSet`: the point the sync engine plugs in. An empty burst
    /// (nothing pending, no rescan asked) is not emitted.
    pub(super) fn flush(&mut self) {
        let set = self.pending.take(&self.root);
        if set.full_rescan || !set.added.is_empty() || !set.changed.is_empty() || !set.removed.is_empty() {
            (self.on_change)(set);
        }
    }
}
