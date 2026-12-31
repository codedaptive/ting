// codechi:test rit
//! The body that scopes a declaration.

use super::lexical_scope_of::lexical_scope_of;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(kind: NodeKind, name: &str, qn: &str, start: u32, end: u32) -> Node {
    let mut n = node(qn, kind, name, qn, "a.swift", Language::Swift, start);
    n.end_line = end;
    n
}

#[test]
fn a_type_or_function_nested_in_a_function() {
    let f = at(NodeKind::Function, "test_x", "test_x", 1, 20);
    let req = at(NodeKind::Class, "Request", "test_x::Request", 3, 10);
    let perm = at(
        NodeKind::Method,
        "has_perm",
        "test_x::Request::has_perm",
        4,
        6,
    );
    let helper = at(NodeKind::Function, "helper", "test_x::helper", 12, 14);
    let ctx = context_of(vec![f, req.clone(), perm.clone(), helper.clone()]);
    assert_eq!(lexical_scope_of(&req, &ctx), Some((1, 20)));
    assert_eq!(lexical_scope_of(&perm, &ctx), Some((1, 20)));
    assert_eq!(lexical_scope_of(&helper, &ctx), Some((1, 20)));
}

#[test]
fn a_method_on_a_class_or_a_top_level_declaration_has_none() {
    let cls = at(NodeKind::Class, "Store", "Store", 1, 20);
    let save = at(NodeKind::Method, "save", "Store::save", 2, 5);
    let method_in_method = at(NodeKind::Method, "inner", "Store::save::inner", 3, 4);
    let ctx = context_of(vec![cls.clone(), save.clone(), method_in_method.clone()]);
    assert_eq!(lexical_scope_of(&save, &ctx), None);
    assert_eq!(lexical_scope_of(&cls, &ctx), None);
    assert_eq!(lexical_scope_of(&method_in_method, &ctx), None);
}
