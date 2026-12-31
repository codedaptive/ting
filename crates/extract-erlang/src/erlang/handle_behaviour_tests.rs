// codechi:test rit
use super::test_support::*;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn behaviour_reference_is_attributed_to_the_namespace_and_positioned_on_the_attribute() {
    let result = run("-module(m).\n-behaviour('contract').\nf() -> ok.");
    let reference = result
        .unresolved_references
        .iter()
        .find(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
        .unwrap();
    assert_eq!(reference.from_node_id, named(&result, "m").id);
    assert_eq!(
        (&*reference.reference_name, reference.line, reference.column),
        ("contract", 2, 0)
    );
}
