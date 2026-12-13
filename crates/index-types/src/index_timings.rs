//! `IndexTimings`: where a cold build spent its time.

/// Milliseconds per step of `index_repo`. `scan_ms`, `write_ms`, `resolve_ms` and `total_ms` are wall time on the
/// calling thread; `extract_ms` is the sum of each file's read and extraction time over every worker thread (a file
/// abandoned past its budget adds the time it was waited on, 3 budgets), so with several threads it can exceed
/// `total_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct IndexTimings {
    /// Discovery.
    pub scan_ms: f64,
    /// Reading, hashing and extracting, summed over files.
    pub extract_ms: f64,
    /// Store writes.
    pub write_ms: f64,
    /// Resolution, 0 when it did not run.
    pub resolve_ms: f64,
    /// The whole build.
    pub total_ms: f64,
}
