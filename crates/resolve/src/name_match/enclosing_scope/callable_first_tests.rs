// codechi:test rit
use super::callable_first::callable_first;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn named(id: &str, kind: NodeKind) -> Node {
    node(id, kind, "run", "Owner::run", "app.scala", Language::Scala, 1)
}

// Fork name-matcher.ts:14281-14282: callables first, a stable sort.
#[test]
fn zut_callables_first_in_their_order() {
    let found = [
        named("val", NodeKind::Variable),
        named("m1", NodeKind::Method),
        named("cls", NodeKind::Class),
        named("f", NodeKind::Function),
        named("m2", NodeKind::Method),
    ];
    let ids: Vec<&str> = callable_first(&found).iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["m1", "f", "m2", "val", "cls"]);
}
