//! `SyncPlan`: the reconcile's verdicts, gathered.

use ::source_files::SourceStat;

/// The paths a reconcile found, each list in candidate order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncPlan {
    /// Not indexed before: extract.
    pub added: Vec<String>,
    /// Indexed with other content: extract again.
    pub modified: Vec<String>,
    /// Indexed and gone: delete.
    pub removed: Vec<String>,
    /// Indexed with matching stat or content, including paths needing only a stat refresh.
    pub unchanged: usize,
    /// Matching content hash under another stat: refresh only size and mtime, keeping the extraction rows.
    pub restat: Vec<(String, SourceStat)>,
    /// Present but unreadable, with the read error.
    pub unreadable: Vec<(String, String)>,
}
