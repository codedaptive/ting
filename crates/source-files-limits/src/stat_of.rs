//! `stat_of`: a `SourceStat` from a file's metadata and a size.

use std::fs::Metadata;
use std::time::UNIX_EPOCH;

use source_data::SourceStat;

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

/// Return metadata for a regular source without opening its contents.
pub fn stat(path: &std::path::Path) -> std::io::Result<SourceStat> {
    let metadata = super::read_bounded_with::regular_file(std::fs::metadata(path)?)?;
    Ok(stat_of(&metadata, metadata.len()))
}
