// codechi:test rit
use super::objc_declared_type_pool::objc_declared_type_pool;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn declared() -> UnresolvedRef {
    uref("struct:Holder.h:holder:2", "Widget", EdgeKind::References.into(), "Holder.h", Language::Objc, 2)
}

fn candidate(id: &str, kind: NodeKind, path: &str) -> Node {
    node(id, kind, "Widget", "Widget", path, Language::Objc, 1)
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

#[test]
fn zut_objc_declared_type_pool_leaves_other_refs_unchanged() {
    let nodes = vec![candidate("f", NodeKind::Function, "x.m"), candidate("c", NodeKind::Class, "Widget.h")];
    for r in [
        uref("function:Holder.h:f:2", "Widget", EdgeKind::References.into(), "Holder.h", Language::Objc, 2),
        uref("struct:Holder.h:s:2", "Widget", EdgeKind::Calls.into(), "Holder.h", Language::Objc, 2),
        uref("struct:Holder.h:s:2", "Widget", EdgeKind::References.into(), "Holder.h", Language::C, 2),
    ] {
        assert_eq!(ids(objc_declared_type_pool(&r, nodes.clone())), ["f", "c"]);
    }
}

#[test]
fn zut_objc_declared_type_pool_keeps_only_six_declaration_kinds_in_order() {
    let nodes = vec![
        candidate("function", NodeKind::Function, "types.h"),
        candidate("class", NodeKind::Class, "types.h"),
        candidate("protocol", NodeKind::Protocol, "types.h"),
        candidate("struct", NodeKind::Struct, "types.h"),
        candidate("union", NodeKind::Union, "types.h"),
        candidate("enum", NodeKind::Enum, "types.h"),
        candidate("alias", NodeKind::TypeAlias, "types.h"),
        candidate("variable", NodeKind::Variable, "types.h"),
        candidate("interface", NodeKind::Interface, "types.h"),
        candidate("method", NodeKind::Method, "types.h"),
    ];
    assert_eq!(ids(objc_declared_type_pool(&declared(), nodes)), ["class", "protocol", "struct", "union", "enum", "alias"]);
}

#[test]
fn zut_objc_declared_type_pool_prefers_own_header_and_preserves_order() {
    let nodes = vec![
        candidate("category", NodeKind::Class, "Widget+Extra.h"),
        candidate("nested", NodeKind::Protocol, "lib/Widget.h"),
        candidate("root", NodeKind::Class, "Widget.h"),
        candidate("suffix_only", NodeKind::Class, "NotWidget.h"),
    ];
    assert_eq!(ids(objc_declared_type_pool(&declared(), nodes)), ["nested", "root"]);
}

#[test]
fn zut_objc_declared_type_pool_visible_includes_same_file_and_non_c_sources() {
    let mut r = declared();
    r.file_path = "Holder.M".into();
    let nodes = vec![
        candidate("c", NodeKind::Class, "a.c"),
        candidate("cc", NodeKind::Class, "a.CC"),
        candidate("cpp", NodeKind::Class, "a.cpp"),
        candidate("cxx", NodeKind::Class, "a.CXX"),
        candidate("cplus", NodeKind::Class, "a.C++"),
        candidate("m", NodeKind::Class, "a.m"),
        candidate("mm", NodeKind::Class, "a.MM"),
        candidate("local", NodeKind::Struct, "Holder.M"),
        candidate("header", NodeKind::Class, "Other.h"),
        candidate("other", NodeKind::Enum, "other.swift"),
    ];
    assert_eq!(ids(objc_declared_type_pool(&r, nodes)), ["local", "header", "other"]);
}

#[test]
fn zut_objc_declared_type_pool_falls_back_to_kind_filtered_when_none_visible() {
    let nodes = vec![
        candidate("first", NodeKind::Struct, "one.m"),
        candidate("wrong_kind", NodeKind::Function, "two.m"),
        candidate("second", NodeKind::Class, "three.cpp"),
    ];
    assert_eq!(ids(objc_declared_type_pool(&declared(), nodes)), ["first", "second"]);
}

#[test]
fn zut_objc_declared_type_pool_returns_empty_when_no_type_kinds() {
    let nodes = vec![candidate("f", NodeKind::Function, "types.h"), candidate("v", NodeKind::Variable, "types.h")];
    assert!(objc_declared_type_pool(&declared(), nodes).is_empty());
}
