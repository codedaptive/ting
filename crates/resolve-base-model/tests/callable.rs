use resolve_base_model::types::is_callable;
use shared_model::NodeKind;

#[test]
fn call_targets() {
    assert!(is_callable(NodeKind::Method));
    assert!(is_callable(NodeKind::Function));
    for kind in [NodeKind::Class, NodeKind::Property, NodeKind::Variable, NodeKind::Constant] {
        assert!(!is_callable(kind));
    }
}
