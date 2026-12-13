//! Structured context, independent of persistence and transport.
use crate::{CodeBlock, ContextStats};
use graph::graph::traversal::Subgraph;
use shared::Node;
#[derive(Clone, Debug)]
pub struct TaskContext {
    pub query: String,
    pub subgraph: Subgraph,
    pub entry_points: Vec<Node>,
    pub code_blocks: Vec<CodeBlock>,
    pub related_files: Vec<String>,
    pub summary: String,
    pub stats: ContextStats,
}
