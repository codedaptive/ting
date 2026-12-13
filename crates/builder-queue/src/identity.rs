use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// 32 lowercase hex characters (QueueKit's job id form): a hash of this process, the wall clock's nanoseconds, a
/// per-process counter and `root`. The counter alone keeps ids apart within a process; the process id and the
/// time keep them apart from the ids a builder that ran before wrote into the same file. The id is never used for
/// order (the queue's clock is), so the wall clock is read here directly.
pub(crate) fn new_job_id(root: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let digest = Sha256::digest(format!("{}:{nanos}:{n}:{root}", std::process::id()));
    digest[..16].iter().map(|b| format!("{b:02x}")).collect()
}

/// The (milliseconds, count) stamp after `last` at `now_ms`: `now_ms` with count 0 once the clock has moved past
/// `last`, else `last` with its count one up. Stamps so only rise, also when two jobs are written in one
/// millisecond or the clock steps back, and QueueKit's claim (by stamp) gives jobs back in the order written.
pub(crate) fn next_stamp(last: (i64, i32), now_ms: u64) -> (i64, i32) {
    let now = i64::try_from(now_ms).unwrap_or(i64::MAX);
    if now > last.0 {
        (now, 0)
    } else {
        (last.0, last.1.saturating_add(1))
    }
}

/// Milliseconds since the Unix epoch. The queue reads time only through this, so a test moves time by hand: it
/// orders jobs written in one millisecond, and holds a retry until its backoff has passed.
pub trait QueueClock: Send + Sync {
    fn now_ms(&self) -> u64;
}

/// The wall clock. A time before the epoch reads as 0.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl QueueClock for SystemClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
    }
}
