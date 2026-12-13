//! Ordinary retrieval uses high-information definitions; the unset kind option leaves special channels available.
use crate::FindRelevantContextOptions;
impl Default for FindRelevantContextOptions {
    fn default() -> Self {
        Self {
            search_limit: 3,
            traversal_depth: 1,
            max_nodes: 20,
            min_score: 0.3,
            edge_kinds: Vec::new(),
            node_kinds: None,
            seed_names: Vec::new(),
            is_test_query: false,
        }
    }
}
