// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "class Base {}
class Middle: Base {}
class Leaf: Middle {}
struct HV: View2 {}
extension View2 {
}
enum K: String {
    case a
}
extension String {
}
";

fn paths(chain: Vec<(String, Vec<::shared::Node>)>) -> Vec<String> {
    chain.into_iter().map(|(p, _)| p).collect()
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn resolved_supertypes_nearest_first() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let leaf = node_at(&ctx, A, 3);
    assert_eq!(
        paths(t.swift_supertype_chain(&[leaf], "Leaf")),
        ["Middle", "Base"]
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_extended_only_conformance_adds_its_extensions_but_a_raw_value_type_does_not() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let hv = node_at(&ctx, A, 4);
    let chain = t.swift_supertype_chain(&[hv], "HV");
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].0, "View2");
    assert_eq!(chain[0].1[0].id, node_at(&ctx, A, 5).id);
    let k = node_at(&ctx, A, 7);
    assert!(t.swift_supertype_chain(&[k], "K").is_empty());
}
