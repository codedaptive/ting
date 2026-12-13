//! `PathChange`: what a sync found for one path, comparing disk with the store.

use ::source_files::SourceStat;

/// The verdict of `classify_path` for one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathChange {
    /// Indexed, with matching stat or content hash and no stat refresh needed: no work.
    Unchanged,
    /// Matching content hash under another size or mtime: keep the rows and refresh only the record's stat.
    Restat(SourceStat),
    /// Not indexed, and a file to index: extract it.
    Added,
    /// Indexed, and its content hash differs or its grammar failed to load: extract it again.
    Modified,
    /// Indexed, and gone, out of scope, or no longer text to index: delete its rows.
    Removed,
    /// Not indexed and nothing to index: no work.
    Absent,
    /// Present but could not be read; its rows, if any, are kept, and the path is reported as failed.
    Unreadable(String),
}
