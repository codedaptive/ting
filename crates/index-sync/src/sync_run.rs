//! `SyncRun`: what every step of one sync reads.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use ::store::Store;
use index_types::IndexOptions;

/// The fixed inputs of one sync, passed to its steps together.
pub struct SyncRun<'a> {
    pub root: &'a Path,
    pub store: &'a Store,
    pub options: &'a IndexOptions<'a>,
    /// The clock reading every record and node written by this sync gets, and the metadata rows' stamp.
    pub indexed_at: i64,
    pub cancel: Option<&'a AtomicBool>,
    /// When the sync began, before its walk or its store lookups: the start of `scan_ms` and `total_ms`.
    pub started: Instant,
}
