//! `ExtractionResult`: what parsing one source file produces.

use super::edge::Edge;
use super::extraction_error::ExtractionError;
use super::node::Node;
use super::unresolved_reference::UnresolvedReference;

/// The result of parsing one source file. (CodeGraph's `kernelBuffers` deferred-decode transport is a Node-boundary
/// device and has no counterpart here: the kernel's tables are decoded straight into these vectors.)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExtractionResult {
    /// Extracted nodes.
    pub nodes: Vec<Node>,
    /// Extracted edges.
    pub edges: Vec<Edge>,
    /// References that could not be resolved yet.
    pub unresolved_references: Vec<UnresolvedReference>,
    /// Errors during extraction.
    pub errors: Vec<ExtractionError>,
    /// Extraction duration in milliseconds.
    pub duration_ms: f64,
    /// True when only the fallback walker read the file, not the grammar's parse.
    /// False by default.
    pub fallback_only: bool,
}
