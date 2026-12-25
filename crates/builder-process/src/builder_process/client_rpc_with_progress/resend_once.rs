use std::time::{Duration, Instant};

use super::{target, ClientState};
use ::watch_sync::WatchSyncError;

pub(super) struct ResendOnce {
    pub(super) lost: String,
    pub(super) resent: bool,
    pub(super) lost_at: Option<Instant>,
}

impl ResendOnce {
    pub(super) fn new(lost: String) -> ResendOnce {
        ResendOnce { lost, resent: false, lost_at: None }
    }

    pub(super) fn give_up(&mut self, state: &ClientState, generation: u64, up_wait: Duration, now: Instant) -> Option<WatchSyncError> {
        if state.child.as_ref().map(|child| child.generation) == Some(generation) {
            return None;
        }
        let lost_at = *self.lost_at.get_or_insert(now);
        let next = target(state).is_some_and(|(next, _)| next != generation);
        if self.resent || (!next && now.saturating_duration_since(lost_at) >= up_wait) {
            return Some(WatchSyncError::Failed(self.lost.clone()));
        }
        if next {
            self.resent = true;
        }
        None
    }
}
