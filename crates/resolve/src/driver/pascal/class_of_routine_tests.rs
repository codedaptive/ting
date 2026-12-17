// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{class_of_routine, PascalMemo};
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

#[test]
fn zut_class_of_routine() {
    let long_b = pnode("foo_b", NodeKind::Class, "TFoo", "TFoo", "b.pas", 1);
    let ctx = project(
        &[("a.pas", ""), ("b.pas", ""), ("c.pas", ""), ("g.go", "")],
        vec![
            pnode("foo_a", NodeKind::Class, "TFoo", "TFoo", "a.pas", 1),
            Node { end_line: 40, ..long_b },
            node("go", NodeKind::Class, "TGo", "TGo", "g.go", Language::Go, 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (pnode("bar", NodeKind::Method, "Bar", "TFoo::Bar", "a.pas", 5), Some("foo_a")),
        (pnode("baz", NodeKind::Method, "Baz", "TFoo::Baz", "c.pas", 5), Some("foo_b")),
        (pnode("inner", NodeKind::Function, "Inner", "TFoo::Inner", "a.pas", 5), None),
        (pnode("free", NodeKind::Method, "Free", "Free", "a.pas", 5), None),
        (pnode("run", NodeKind::Method, "Run", "TGo::Run", "g.go", 5), None),
    ];
    for (routine, expected) in rows {
        let found = class_of_routine(&routine, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{}", routine.qualified_name);
    }
}
