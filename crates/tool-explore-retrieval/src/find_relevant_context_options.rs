//! Retrieval and graph expansion bounds from context/index.ts.
use shared_model::{EdgeKind, NodeKind};
#[derive(Clone, Debug)]
pub struct FindRelevantContextOptions {
    pub search_limit: usize,
    pub traversal_depth: u32,
    pub max_nodes: usize,
    pub min_score: f64,
    pub edge_kinds: Vec<EdgeKind>,
    /// None selects high-value kinds for exact/seed/text/traversal while allowing special filename/copybook channels.
    /// Some(empty) leaves exact/seed/traversal and special channels unrestricted; text instead uses the
    /// 21-kind fallback excluding Import and Parameter. Some(nonempty) supplies candidate kinds and gates special channels.
    pub node_kinds: Option<Vec<NodeKind>>,
    pub seed_names: Vec<String>,
    /// Set by retrieval from the original query, before graph expansion.
    pub is_test_query: bool,
}
