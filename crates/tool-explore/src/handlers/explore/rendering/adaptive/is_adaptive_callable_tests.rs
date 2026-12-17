// codechi:test zut
use super::*;
use ::shared::NodeKind;
#[test]
fn executable_definitions_but_not_structural_signatures_compete_for_bodies() {
    for kind in [NodeKind::Function, NodeKind::Method, NodeKind::Component] {
        assert!(is_adaptive_callable(kind));
    }
    for kind in [
        NodeKind::Class,
        NodeKind::Interface,
        NodeKind::Property,
        NodeKind::Export,
    ] {
        assert!(!is_adaptive_callable(kind));
    }
}
