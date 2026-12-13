//! `Impacted`: a dependent the blast walk reached.

use tool_support::queries_shared::BlastNode;

/// A dependent the walk reached from a seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Impacted {
    /// The dependent node.
    pub node: BlastNode,
    /// The kind of the edge the walk arrived by.
    pub relation: String,
    /// Hops from the nearest seed, 1-based.
    pub depth: u32,
    /// True when the walk reaches this dependent within the depth only through at least one questionable call
    /// edge, from every changed file that reaches it. Always false under `strict`.
    pub questionable: bool,
}
