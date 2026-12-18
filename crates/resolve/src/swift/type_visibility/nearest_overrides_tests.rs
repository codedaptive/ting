// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const A: &str = "A.swift";
const SRC: &str = "class Base {
    func make() {}
}
class Middle: Base {
    func make() {}
}
class Leaf: Middle {
}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_override_hides_the_member_it_overrides() {
    let ctx = swift_project(&[(A, SRC)]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let leaf = node_at(&ctx, A, 7);
    let chain = t.swift_supertype_chain(&[leaf], "Leaf");
    let (base, middle) = (node_at(&ctx, A, 2), node_at(&ctx, A, 5));
    let kept = t.nearest_overrides(vec![base.clone(), middle.clone()], &chain);
    assert_eq!(kept.iter().map(|n| &n.id).collect::<Vec<_>>(), [&middle.id]);
    let one = t.nearest_overrides(vec![base.clone()], &chain);
    assert_eq!(one.len(), 1);
}
