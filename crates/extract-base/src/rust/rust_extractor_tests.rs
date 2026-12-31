// codechi:test zit
//! Fork walker golden: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe: crates/extract/tests/extract/defer_recipe/README.md.
use super::RustExtractor;
use crate::tree_sitter::{extract_tree_sitter, LanguageExtractor};
use ::shared::{NodeKind, Visibility};
use serde_json::{json, Value};
use crate::tree_sitter::WalkSource;

#[test]
#[ignore = "reads fixtures from disk"]
fn defer_fallback_rust_walker_torture_matches_fork() {
    let source = include_str!("../../../extract/tests/extract/fixtures/defer_fallback/torture.rs");
    let expected: Value = serde_json::from_str(include_str!("../../../extract/tests/extract/golden/defer_fallback/torture.rs.json")).unwrap();
    let result = extract_tree_sitter("torture.rs", source, &RustExtractor::default());
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    let actual = json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors});
    assert_eq!(actual, expected);
}

#[test]
#[ignore = "reads fixtures from disk"]
fn defer_fallback_rust_import_names_are_root_modules() {
    let source = include_str!("../../../extract/tests/extract/fixtures/defer_fallback/rust_imports.rs");
    let result = extract_tree_sitter("rust_imports.rs", source, &RustExtractor::default());
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import)
        .map(|n| (n.name.as_str(), n.signature.as_deref())).collect();
    assert_eq!(imports, [
        ("alpha", Some("use alpha;")), ("crate", Some("use crate::a::X;")),
        ("super", Some("use super::b::Y;")), ("self", Some("use self::c::Z;")),
        ("root", Some("use root::nested::Type;")),
    ]);
}

fn parse(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser.parse(source, None).unwrap()
}

#[test]
fn defer_fallback_rust_return_type_normalizes_receiver_types() {
    let extractor = RustExtractor::default();
    for (written, expected) in [
        ("Self", Some("self")), ("&Foo", Some("Foo")),
        ("Vec<Foo>", Some("Vec")), ("a::Foo", Some("Foo")),
        ("u32", None), ("()", None), ("(Foo, Bar)", None),
    ] {
        let source = format!("fn f() -> {written} {{ loop {{}} }}");
        let tree = parse(&source);
        let node = tree.root_node().named_child(0).unwrap();
        assert_eq!(extractor.metadata().return_type(node, &WalkSource::utf8(&source)).as_deref(), expected, "{written}");
    }
}

#[test]
fn defer_fallback_rust_visibility_defaults_private_and_accepts_pub() {
    let extractor = RustExtractor::default();
    for (source, expected) in [("fn f() {}", Visibility::Private), ("pub fn f() {}", Visibility::Public), ("pub(crate) fn f() {}", Visibility::Public)] {
        let tree = parse(source);
        assert_eq!(extractor.metadata().visibility_in(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(source)), Some(expected));
    }
}

#[test]
fn defer_fallback_rust_async_flag_follows_fork_syntax() {
    let extractor = RustExtractor::default();
    for source in ["fn f() {}", "async fn f() {}"] {
        let tree = parse(source);
        let node = tree.root_node().named_child(0).unwrap();
        // The fork's torture.rs pins async fn as false because async is nested in modifiers.
        assert_eq!(extractor.metadata().is_async_in(node, &WalkSource::utf8(source)), Some(false));
    }
}

#[test]
fn defer_fallback_rust_signature_keeps_parameters_and_return_type() {
    let source = "pub fn f(x: &Foo) -> Vec<Bar> { loop {} }";
    let tree = parse(source);
    assert_eq!(RustExtractor::default().metadata().signature(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(source)).as_deref(), Some("(x: &Foo) -> Vec<Bar>"));
}

