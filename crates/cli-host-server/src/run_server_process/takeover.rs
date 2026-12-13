use super::{Duration, SystemTime, UNIX_EPOCH};

/// Rounds of take-the-lock, as the fork's: the lock resolves on the first in practice, and the rest only
/// cover clearing a stale lock (a dead holder, one that did not answer as the server, a copied record).
pub(super) const TAKEOVER_ATTEMPTS: usize = 5;
pub(super) const TAKEOVER_RETRY: Duration = Duration::from_millis(100);
/// How long a probe of the lock's holder waits for its hello.
pub(super) const PROBE_TIMEOUT: Duration = Duration::from_secs(1);

pub(super) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
