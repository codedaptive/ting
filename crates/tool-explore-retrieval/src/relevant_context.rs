//! Context retrieval's graph and honest confidence signal.
use ::graph_traversal::Subgraph;
#[derive(Clone, Debug)]
pub struct RelevantContext {
    pub subgraph: Subgraph,
    pub low_confidence: bool,
}
