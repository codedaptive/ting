//! `Daemon::client_count`.

use super::{lock_ignoring_poison, Daemon};
use crate::http::HTTP_SESSION_IDLE;
use std::time::Duration;

impl Daemon {
    /// How many connections the server is serving now. A connection leaves the count once its client has
    /// closed it and its session has ended.
    pub fn client_count(&self) -> usize {
        self.clients.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Keep connected clients and long calls alive. With no connections, stop once even the
    /// most recently used HTTP session would have expired.
    pub fn idle_at(&self, now_ms: u64) -> bool {
        idle_expired(self.engine.last_call.at(), now_ms, || {
            self.client_count() != 0
                || lock_ignoring_poison(&self.http).as_ref().is_some_and(|http| http.has_connections())
        })
    }
}

pub(super) fn idle_expired(last_ms: u64, now_ms: u64, connected: impl FnOnce() -> bool) -> bool {
    Duration::from_millis(now_ms.saturating_sub(last_ms)) >= HTTP_SESSION_IDLE && !connected()
}
