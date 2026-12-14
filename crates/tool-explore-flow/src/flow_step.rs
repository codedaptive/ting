//! One node of a flow, with the recorded edge into it from the preceding step.
use shared_model::{Edge, Node};
#[derive(Clone, Debug)]
pub struct FlowStep {
    pub node: Node,
    pub edge: Option<Edge>,
}
