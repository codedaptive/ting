// codechi:test zut
use super::rust_nodes_changed;
use crate::definition_reach_tests::node;
use ::shared::{Language, Node, NodeKind, Visibility};

#[test]
fn zut_rust_nodes_changed() {
    let base = node("src/lib.rs", "f", NodeKind::Function, Language::Rust);
    let before = std::slice::from_ref(&base);
    for (field, after, expected) in [
        ("kind", vec![Node { kind: NodeKind::File, ..base.clone() }], true),
        ("name", vec![Node { name: "g".into(), ..base.clone() }], true),
        ("qualified_name", vec![Node { qualified_name: "m::f".into(), ..base.clone() }], true),
        ("file_path", vec![Node { file_path: "src/other.rs".into(), ..base.clone() }], true),
        ("language", vec![Node { language: Language::Python, ..base.clone() }], true),
        ("visibility", vec![Node { visibility: Some(Visibility::Public), ..base.clone() }], true),
        ("signature", vec![Node { signature: Some("fn f()".into()), ..base.clone() }], true),
        ("return_type", vec![Node { return_type: Some("T".into()), ..base.clone() }], true),
        ("docstring", vec![Node { docstring: Some("docs".into()), ..base.clone() }], true),
        ("decorators", vec![Node { decorators: Some(vec!["test".into()]), ..base.clone() }], true),
        ("type_parameters", vec![Node { type_parameters: Some(vec!["T".into()]), ..base.clone() }], true),
        ("is_exported", vec![Node { is_exported: Some(false), ..base.clone() }], true),
        ("is_async", vec![Node { is_async: Some(true), ..base.clone() }], true),
        ("is_static", vec![Node { is_static: Some(true), ..base.clone() }], true),
        ("is_abstract", vec![Node { is_abstract: Some(true), ..base.clone() }], true),
        ("position", vec![Node { start_line: 2, end_line: 3, start_column: 1, end_column: 4, ..base.clone() }], false),
        ("added", vec![base.clone(), node("src/lib.rs", "g", NodeKind::Function, Language::Rust)], true),
    ] {
        assert_eq!(rust_nodes_changed(before, &after), expected, "{field}");
    }
}
