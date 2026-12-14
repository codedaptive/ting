//! One candidate file and the evidence that earns its source allocation.
use shared_model::Node;
use tool_explore_diagnostics::ExploreCandidateMeta;
#[derive(Clone)]
pub struct ExploreFileGroup {
    pub path: String,
    pub nodes: Vec<Node>,
    pub meta: ExploreCandidateMeta,
}
