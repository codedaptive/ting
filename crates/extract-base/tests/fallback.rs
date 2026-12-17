//! Fork walker golden: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe: crates/extract-golden/tests/extract/defer_recipe/README.md.
use ::shared_model::{NodeKind, Visibility};
use extract_base_context::LanguageExtractor;
use extract_base_positions::WalkSource;
use extract_base::rust::RustExtractor;
use extract_base::tree_sitter::extract_tree_sitter;
use serde_json::{json, Value};

#[test]
fn defer_fallback_rust_walker_torture_matches_fork() {
    let source = include_str!("../../extract-golden/tests/extract/fixtures/defer_fallback/torture.rs");
    let expected: Value = serde_json::from_str(include_str!(
        "../../extract-golden/tests/extract/golden/defer_fallback/torture.rs.json"
    ))
    .unwrap();
    let result = extract_tree_sitter("torture.rs", source, &RustExtractor::default());
    let nodes: Vec<Value> = result
        .nodes
        .iter()
        .map(|node| {
            let mut value = serde_json::to_value(node).unwrap();
            value.as_object_mut().unwrap().remove("updatedAt");
            value
        })
        .collect();
    let actual = json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors});
    assert_eq!(actual, expected);
}

#[test]
fn defer_fallback_rust_import_names_are_root_modules() {
    let source = include_str!("../../extract-golden/tests/extract/fixtures/defer_fallback/rust_imports.rs");
    let result = extract_tree_sitter("rust_imports.rs", source, &RustExtractor::default());
    let imports: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Import)
        .map(|n| (n.name.as_str(), n.signature.as_deref()))
        .collect();
    assert_eq!(
        imports,
        [
            ("alpha", Some("use alpha;")),
            ("crate", Some("use crate::a::X;")),
            ("super", Some("use super::b::Y;")),
            ("self", Some("use self::c::Z;")),
            ("root", Some("use root::nested::Type;")),
        ]
    );
}

fn parse(source: &str) -> tree_sitter::Tree {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser.parse(source, None).unwrap()
}

#[test]
fn rust_metadata_normalizes_receiver_types_and_visibility() {
    let extractor = RustExtractor::default();
    for (written, expected) in [
        ("Self", Some("self")),
        ("&Foo", Some("Foo")),
        ("Vec<Foo>", Some("Vec")),
        ("a::Foo", Some("Foo")),
        ("u32", None),
        ("()", None),
        ("(Foo, Bar)", None),
    ] {
        let source = format!("fn f() -> {written} {{ loop {{}} }}");
        let tree = parse(&source);
        let node = tree.root_node().named_child(0).unwrap();
        assert_eq!(
            extractor.metadata().return_type(node, &WalkSource::utf8(&source)).as_deref(),
            expected,
            "{written}"
        );
    }

    let extractor = RustExtractor::default();
    for (source, expected) in [
        ("fn f() {}", Visibility::Private),
        ("pub fn f() {}", Visibility::Public),
        ("pub(crate) fn f() {}", Visibility::Public),
    ] {
        let tree = parse(source);
        assert_eq!(
            extractor
                .metadata()
                .visibility_in(tree.root_node().named_child(0).unwrap(), &WalkSource::utf8(source)),
            Some(expected)
        );
    }
}
