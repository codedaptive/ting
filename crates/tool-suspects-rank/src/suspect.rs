//! `Suspect`: one target of suspect call edges, with its score and best edges (fork `Suspect`).

use super::{SuspectEdge, SuspectFlag};

/// A call target bound by name only from at least one caller.
#[derive(Debug, Clone, PartialEq)]
pub struct Suspect {
    pub target_id: String,
    pub target_name: String,
    pub target_qualified_name: String,
    pub target_kind: String,
    pub target_file: String,
    pub target_line: u32,
    pub language: String,
    /// The union over all its suspect edges, listed or not, in fork flag order.
    pub flags: Vec<SuspectFlag>,
    /// Function and method nodes of the target's name in its language.
    pub definitions: usize,
    /// The highest edge score over all its suspect edges, listed or not.
    pub score: u32,
    /// Every suspect call edge to this target, before the per-target edge cap.
    pub edge_count: usize,
    /// The best edges, at most `max_edges_per_target`: score desc, caller file, line (none last), caller id.
    pub edges: Vec<SuspectEdge>,
}
