use extract_base::tree_sitter::extract_tree_sitter;
use extract_cfml::cfquery::CfqueryExtractor;
use shared_model::{EdgeKind, NodeKind, ReferenceKind};

#[test]
fn cfquery_extractor_emits_only_calls_from_hash_expressions() {
    let result = extract_tree_sitter("query.sql", "SELECT * FROM pages WHERE id = #getSiteId()#", &CfqueryExtractor);
    assert_eq!(result.unresolved_references.len(), 1);
    let call = &result.unresolved_references[0];
    assert_eq!((call.reference_name.as_str(), call.line, &call.from_node_id), ("getSiteId", 1, &result.nodes[0].id));
    assert!(result.nodes.iter().all(|n| n.kind == NodeKind::File));
    assert!(result.unresolved_references.iter().all(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)));
}
