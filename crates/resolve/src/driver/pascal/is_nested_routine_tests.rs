// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{is_nested_routine, PascalMemo};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_is_nested_routine() {
    let ctx = project(
        &[("u.pas", ""), ("g.go", "")],
        vec![
            pnode("bar", NodeKind::Method, "Bar", "TFoo::Bar", "u.pas", 1),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "u.pas", 10),
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "u.pas", 20),
            node("go_run", NodeKind::Function, "Run", "Run", "g.go", Language::Go, 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (pnode("inner", NodeKind::Function, "Inner", "TFoo::Bar::Inner", "u.pas", 2), true),
        (pnode("inner2", NodeKind::Function, "Inner2", "Helper::Inner2", "u.pas", 11), true),
        (pnode("make", NodeKind::Function, "Make", "TFoo::Make", "u.pas", 21), false),
        (pnode("top", NodeKind::Function, "Top", "Top", "u.pas", 30), false),
        (pnode("x", NodeKind::Method, "X", "TFoo::Bar::X", "u.pas", 3), false),
        (node("go_inner", NodeKind::Function, "Inner", "Run::Inner", "g.go", Language::Go, 2), false),
    ];
    for (n, expected) in rows {
        assert_eq!(is_nested_routine(&n, &ctx, &memo), expected, "{}", n.qualified_name);
    }
}
