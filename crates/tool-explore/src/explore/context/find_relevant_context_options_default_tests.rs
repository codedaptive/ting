// codechi:test zit
use super::*;
use ::shared::NodeKind;
#[test]
fn defaults_include_unions_and_exclude_imports() {
    let o = FindRelevantContextOptions::default();
    assert_eq!((o.max_nodes, o.search_limit, o.traversal_depth), (20, 3, 1));
    assert!(o.node_kinds.is_none());
    assert!(o.ordinary_node_kinds().contains(&NodeKind::Union));
    assert!(!o.ordinary_node_kinds().contains(&NodeKind::Import));
    assert!(!o.ordinary_node_kinds().contains(&NodeKind::Export));
}
