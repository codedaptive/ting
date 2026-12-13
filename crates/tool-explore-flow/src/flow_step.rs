//! One node of a flow, with the recorded edge into it from the preceding step.
use shared::{Edge, Node};
#[derive(Clone, Debug)]
pub struct FlowStep {
    pub node: Node,
    pub edge: Option<Edge>,
}
