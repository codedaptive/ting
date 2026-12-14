//! `OrphansError`: why `find_orphans` could not produce a report (fork orphans.ts `MentionSearchIncompleteError`,
//! and the search failure `runOrphans` reports).

use graph_data::GraphError;
use std::fmt;

/// Why `find_orphans` stopped. Each displays as its message alone.
#[derive(Debug)]
pub enum OrphansError {
    /// An index read failed.
    Store(GraphError),
    /// The text-mention check could not settle a name, so its suspects cannot be called orphaned.
    MentionSearchIncomplete(String),
    /// The text-mention search could not run.
    Search(String),
}

impl fmt::Display for OrphansError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(err) => err.fmt(f),
            Self::MentionSearchIncomplete(message) | Self::Search(message) => f.write_str(message),
        }
    }
}

impl From<GraphError> for OrphansError {
    fn from(err: GraphError) -> Self {
        Self::Store(err)
    }
}
