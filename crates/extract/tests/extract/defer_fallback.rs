// codechi:test rit
//! Fork goldens: the fork at e338c283 (its wasm walker, native kernel off; tree-sitter-swift 0.7.4), made as
//! crates/extract/tests/extract/defer_recipe/README.md describes for the Swift fixtures.
//! `fallback_only_identifies_walker_results` checks the `fallback_only` mark instead, which no golden pins.

use serde_json::{json, Value};
use ::extract::{extract_file, extract_language_source, extract_language_source_with};
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language};

pub(crate) fn full_result(result: &ExtractionResult) -> Value {
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors})
}

fn check(name: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let kernel = extract_file(name, &source, Language::Swift);
    assert!(matches!(kernel, Err(KernelError::Defer(_))), "fixture must defer: {kernel:?}");
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap()).unwrap();
    let actual = extract_language_source(name, &source, Language::Swift).expect("walker fallback");
    assert_eq!(full_result(&actual), expected, "{name}");
}

#[test]
fn fallback_only_identifies_walker_results() {
    for (name, path, source, language, expected) in [
        ("python", "a.py", "def f():\n    pass\n", Language::Python, false),
        ("vue", "App.vue", "<template><div>Hello</div></template>\n", Language::Vue, false),
        ("swift", "Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift, true),
    ] {
        let result = extract_language_source_with(path, source, language, &ExtractCancel::new()).unwrap();
        assert_eq!(result.fallback_only, expected, "{name}");
    }
}

#[test]
fn defer_fallback_swift_declarations_match_fork() { check("declarations.swift"); }

#[test]
fn defer_fallback_swift_composition_matches_fork() { check("composition.swift"); }

#[test]
fn defer_fallback_clean_swift_retains_kernel_result() {
    let source = "struct A { func f() -> Int { 1 } }\n";
    let kernel = extract_file("A.swift", source, Language::Swift).unwrap();
    let result = extract_language_source("A.swift", source, Language::Swift).unwrap();
    assert_eq!(full_result(&result), full_result(&kernel));
}

#[test]
fn defer_fallback_deep_swift_is_safe_on_a_small_stack() {
    let source = format!("func f() {{\n{}1{}\n}}\nfunc broken( {{\n", "(".repeat(5000), ")".repeat(5000));
    let result = std::thread::Builder::new().stack_size(1 << 20).spawn(move || {
        assert!(matches!(extract_file("deep.swift", &source, Language::Swift), Err(KernelError::Defer(_))));
        extract_language_source("deep.swift", &source, Language::Swift)
    }).unwrap().join().expect("small-stack extraction panicked");
    assert!(matches!(result, Ok(_) | Err(KernelError::Defer(_))), "{result:?}");
}
