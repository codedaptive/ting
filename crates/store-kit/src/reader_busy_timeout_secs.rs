//! The lock-wait budget shared by readers and location probes.

/// How long a reader's and the probe's Kit connection wait for SQLite's lock, in seconds.
/// Nonzero because the Kit reports version 0 when its version read fails, including on contention.
pub const READER_BUSY_TIMEOUT_SECS: f64 = 5.0;
