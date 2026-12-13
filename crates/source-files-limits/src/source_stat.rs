//! `SourceStat`: what the index records about a file on disk besides its content.

/// A file's size in bytes and its modification time in whole milliseconds since the epoch. The fork stores
/// `stats.mtimeMs`, which can carry a fraction; this keeps the whole milliseconds, which is what the fork's sync
/// compares (`Math.floor(mtimeMs)`) and what `FileRecord::modified_at` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceStat {
    /// Size in bytes.
    pub size: u64,
    /// Last modification time, milliseconds since the epoch.
    pub modified_at: i64,
}
