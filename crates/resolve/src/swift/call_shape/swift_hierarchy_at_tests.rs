// codechi:test rit
use super::swift_hierarchy_at::swift_hierarchy_at;
use super::swift_type_closure::swift_type_closure;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file(
        "A.swift",
        "class Leaf: Mid {\n  func f() { g() }\n}\nclass Mid: Base {}\n",
    );
    for (id, name, line) in [("1", "Leaf", 1), ("2", "Mid", 4)] {
        let mut n = node(
            id,
            NodeKind::Class,
            name,
            name,
            "A.swift",
            Language::Swift,
            line,
        );
        n.end_line = if name == "Leaf" { 3 } else { 4 };
        c.add_node(n);
    }
    c
}

#[test]
fn the_types_around_the_call_then_what_they_inherit() {
    let r = uref(
        "f",
        "g",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        2,
    );
    assert_eq!(
        swift_hierarchy_at(&r, &ctx()),
        [
            ("Leaf".to_string(), 0),
            ("Mid".to_string(), 1),
            ("Base".to_string(), 2)
        ]
    );
    let top = uref(
        "f",
        "g",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        9,
    );
    assert!(swift_hierarchy_at(&top, &ctx()).is_empty());
}

#[test]
fn a_types_closure_is_the_type_and_its_supers() {
    assert_eq!(swift_type_closure("Leaf", &ctx()), ["Leaf", "Mid", "Base"]);
}
