//! Swift walker goldens: the fork's wasm walker, without the native kernel, at e338c283 (tree-sitter-swift 0.7.4).
//! Recipe: crates/extract-golden/tests/extract/defer_recipe/README.md.
use extract_base::swift::SwiftExtractor;
use extract_base::tree_sitter::extract_tree_sitter;
use serde_json::{json, Value};

fn check(name: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let expected: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap())
            .unwrap();
    let result = extract_tree_sitter(name, &source, &SwiftExtractor::default());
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
    assert_eq!(actual, expected, "{name}");
}

#[test]
fn swift_walk_matches_the_fork_for_wrapped_and_throwing_calls() {
    check("torture.swift");

    check("TortureTry.swift");

    check("TortureWrappedCalls.swift");
}

use extract_base_context::LanguageHooks;
fn join(source: &str) -> std::borrow::Cow<'_, str> {
    SwiftExtractor::default().pre_parse(source, "file.swift")
}
#[test]
fn composition_join_preserves_offsets_line_endings_and_unrelated_operators() {
    let source = "class S {\n    @A public typealias X = A.Client\n      & B.Client\n      & C.Client\n    let service: any P\n      & Q\n}\n";
    let expected = "class S {\n    @A public typealias X = A.Client&\n       B.Client&\n       C.Client\n    let service: any P&\n       Q\n}\n";
    let actual = join(source);
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), source.len());
    assert_eq!(actual.lines().count(), source.lines().count());

    let source = "func f() {\n  let ok = a\n    && b\n  let n = x\n    &+ y\n  foo(\n    &z)\n}\n";
    assert_eq!(join(source), source);

    let source = "class C {\n  typealias X = A // comment\n    & B\n}\n";
    assert_eq!(join(source), source);

    let source = "struct S {\r\n  typealias X = A\r\n    & B\r\n}\r\n";
    assert_eq!(join(source), "struct S {\r\n  typealias X = A&\r\n     B\r\n}\r\n");
}
