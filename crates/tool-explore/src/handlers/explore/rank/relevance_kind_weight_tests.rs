// codechi:test zut
use super::*;
use ::shared::NodeKind;
#[test]
fn isolated_weak_evidence_and_interface_signatures_are_not_full_bodies() {
    assert_eq!(relevance_kind_weight(NodeKind::Variable, false, true), 0.08);
    assert_eq!(relevance_kind_weight(NodeKind::Method, true, false), 0.5);
    assert_eq!(relevance_kind_weight(NodeKind::Method, false, false), 1.0);
}
