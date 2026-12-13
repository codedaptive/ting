//! `stat_of`: a `SourceStat` from a file's metadata and a size.

use std::fs::Metadata;
use std::time::UNIX_EPOCH;

use super::SourceStat;

/// `size` with the metadata's modification time in whole milliseconds (0 when the platform gives none). Public so
/// sync can pre-filter files by size and mtime from a plain `fs::metadata` without reading them.
pub fn stat_of(metadata: &Metadata, size: u64) -> SourceStat {
    let modified_at = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as i64);
    SourceStat { size, modified_at }
}
