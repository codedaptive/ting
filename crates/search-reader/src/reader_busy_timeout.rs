//! `READER_BUSY_TIMEOUT_SECS`: how long a reader waits for SQLite's lock.

/// A reader takes no write lock and never calls the Kit's `open`, so it waits only on SQLite's own brief locks,
/// such as WAL recovery after a crash; the store's reader uses the same 5 s.
pub(super) const READER_BUSY_TIMEOUT_SECS: f64 = 5.0;
