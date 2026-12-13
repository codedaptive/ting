//! `SinkCall`: one call a `RecordingSearchSink` received.

use std::path::PathBuf;

/// A `SearchSink` call as `RecordingSearchSink` keeps it: the node lists as the ids they held, in the order given.
/// `stamped` is a read and is not kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SinkCall {
    /// `rebuild`, with the ids of the nodes.
    Rebuild { node_ids: Vec<String> },
    /// `begin`.
    Begin,
    /// `replace_file`, with the path and the ids of the nodes.
    ReplaceFile { path: String, node_ids: Vec<String> },
    /// `remove_file`.
    RemoveFile { path: String },
    /// `stamp`, with the revision.
    Stamp { revision: u64 },
    /// `commit`.
    Commit,
    /// `discard`.
    Discard { db_path: PathBuf },
}
