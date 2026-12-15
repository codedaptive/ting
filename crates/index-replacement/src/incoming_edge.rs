//! `IncomingEdge`: an edge into a file from a node in another file, with where its source is.

use shared_model::Edge;
use shared_model::Language;

/// An edge whose target is in the file a sync is about to replace or remove and whose source is in another file
/// (the fork's `getCrossFileIncomingEdgesWithTarget` rows): what `resurrect_ref_from_dropped_edge` needs to turn it
/// back into the reference that made it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct IncomingEdge {
    pub(super) edge: Edge,
    /// The file of the edge's source node.
    pub(super) source_file: String,
    /// The language of the edge's source node.
    pub(super) source_language: Language,
}
