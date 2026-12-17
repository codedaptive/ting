//! `CallSiteRow`: the fork's direct-neighbour row (src/graph/traversal.ts, 4fdda779).

use ::shared_model::Edge;
use ::shared_model::Node;

/// A direct caller or callee with its distinct edge sites to the requested symbol (fork #2909).
#[derive(Debug, Clone, PartialEq)]
pub struct CallSiteRow {
    /// The caller, or for callees the callee.
    pub node: Node,
    /// Every edge once per site, in reader order; the first is the depth-one walk's edge for this neighbour.
    pub edges: Vec<Edge>,
    /// This row's node is the requested symbol itself.
    pub recursive: bool,
}

/// Which direct neighbours to list with all their call sites (fork #2909).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallSiteDirection {
    /// The symbols that call the requested symbol.
    Callers,
    /// The symbols the requested symbol calls.
    Callees,
}
