//! `SyncCandidate`: one path a sync looks at.

use ::source_files::SourceStat;

/// A path to reconcile, with what the store and discovery say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncCandidate {
    /// Root-relative, `/`-separated.
    pub path: String,
    /// The content hash the store records for it; `None` when it is not indexed.
    pub tracked_hash: Option<String>,
    /// The stored size and whole-ms mtime; `None` for a full-content status scan or an unindexed path.
    pub tracked_stat: Option<SourceStat>,
    /// The tracked record has a `parser_error` (grammar-load failure), so matching bytes need extraction.
    /// False for an untracked path or a full-content status scan.
    pub never_parsed: bool,
    /// Whether discovery would index it (in the scan, or passing the same gates for a named path).
    pub in_scope: bool,
}
