//! A plausible runtime target, never a guessed graph edge.
use ::shared_model::Node;
pub(crate) struct BoundaryCandidate {
    pub node: Node,
    pub display: String,
    pub named: bool,
}
