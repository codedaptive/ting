//! Candidate restrictions and ordering read once at a name's source location.

use shared_model::Node;

/// Missing operations leave the candidate pool unchanged.
#[derive(Default)]
pub struct NameRules<'a> {
    /// Reject declarations before counting the surviving namesakes.
    pub admits: Option<Box<dyn Fn(&Node) -> bool + 'a>>,
    /// Apply the call site's preferred declaration order after filtering.
    pub order: Option<Box<dyn Fn(Vec<Node>) -> Vec<Node> + 'a>>,
}
