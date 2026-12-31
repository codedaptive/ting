// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{nested_routine_in_scope, PascalMemo};
use ::resolve_base::types::ResolvedBy;
use ::shared::{Node, NodeKind};

fn nested(id: &str, name: &str, qn: &str, line: u32) -> Node {
    pnode(id, NodeKind::Function, name, qn, "u.pas", line)
}

#[test]
fn zut_nested_routine_in_scope() {
    let ctx = project(
        &[("u.pas", "")],
        vec![
            pnode("bar", NodeKind::Method, "Bar", "TFoo::Bar", "u.pas", 1),
            nested("inner", "Inner", "TFoo::Bar::Inner", 2),
            nested("deep", "Deep", "TFoo::Bar::Inner::Deep", 3),
            nested("bar_x", "X", "TFoo::Bar::X", 4),
            nested("inner_x", "X", "TFoo::Bar::Inner::X", 5),
            nested("late", "Late", "TFoo::Bar::Late", 10),
            pnode("baz", NodeKind::Method, "Baz", "TFoo::Baz", "u.pas", 20),
            nested("baz_inner", "Inner", "TFoo::Baz::Inner", 21),
            pnode("unit_x", NodeKind::Function, "X", "X", "u.pas", 30),
        ],
    );
    let rows = [
        ("bar", "inner", 5, Some("inner")),
        ("deep", "inner", 5, Some("inner")),
        ("baz", "inner", 25, Some("baz_inner")),
        ("deep", "x", 9, Some("inner_x")),
        ("bar", "x", 9, Some("bar_x")),
        ("bar", "late", 5, None),
        ("bar", "late", 12, Some("late")),
        ("baz", "x", 25, None),
        ("u.pas", "inner", 5, None),
        ("bar", "missing", 5, None),
    ];
    for (from, lower, line, expected) in rows {
        // A fresh memo per row: the answer is kept by caller and name, not by line.
        let memo = PascalMemo::default();
        let found = nested_routine_in_scope(lower, &pref(from, "u.pas", line), &ctx, &memo);
        if let Some(found) = &found {
            assert_eq!((found.resolved_by, found.confidence), (ResolvedBy::ExactMatch, 0.95), "{from} {lower}");
        }
        assert_eq!(found.map(|f| f.node.id).as_deref(), expected, "{from} {lower} at {line}");
    }
}
