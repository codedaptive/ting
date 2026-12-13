//! A plausible runtime target, never a guessed graph edge.
use ::shared::Node;
pub(crate) struct BoundaryCandidate {
    pub node: Node,
    pub display: String,
    pub named: bool,
}
