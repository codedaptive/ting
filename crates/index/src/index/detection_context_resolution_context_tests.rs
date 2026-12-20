// codechi:test rit
use std::path::Path;

use super::detection_context::DetectionContext;
use ::resolve_base::context::ResolutionContext;

#[test]
fn zut_graph_queries_are_empty() {
    let context = DetectionContext::new(Path::new("/nonexistent/detect-context-nodes"), &[]);
    assert!(context.get_nodes_in_file("a").is_empty());
    assert!(context.get_nodes_by_name("a").is_empty());
    assert!(context.get_nodes_by_qualified_name("a").is_empty());
    assert!(context.get_node_by_id("a").is_none());
    assert!(context.get_supertype_nodes("a").is_empty());
    assert!(context.get_unresolved_supertype_names("a").is_empty());
}
