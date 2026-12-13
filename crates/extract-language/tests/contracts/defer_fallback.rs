//! Fork goldens: the fork at e338c283 (its wasm walker, native kernel off; tree-sitter-swift 0.7.4), made as
//! crates/extract/tests/extract/defer_recipe/README.md describes for the Swift fixtures.
//! `fallback_only_identifies_walker_results` checks the `fallback_only` mark instead, which no golden pins.

use serde_json::{json, Value};
use extract_kernel::extract_file;
use extract_language::{extract_language_source, extract_language_source_with};
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, NodeKind};

pub(crate) fn full_result(result: &ExtractionResult) -> Value {
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors})
}

#[test]
fn fallback_only_identifies_walker_results() {
    for (path, source, language, fallback, expected) in [
        ("a.py", "def f():\n    pass\n", Language::Python, false, vec![(NodeKind::File, "a.py"), (NodeKind::Function, "f")]),
        ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue, false, vec![(NodeKind::File, "App.vue"), (NodeKind::Component, "App")]),
        ("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift, true, vec![(NodeKind::File, "routes.swift")]),
    ] {
        let result = extract_language_source_with(path, source, language, &ExtractCancel::new()).unwrap();
        assert_eq!(result.fallback_only, fallback, "{path}");
        let nodes: Vec<_> = result.nodes.iter().map(|node| (node.kind, node.name.as_str())).collect();
        assert_eq!(nodes, expected, "{path}");
    }
}

/// Swift comes from e338c283 and the other walkers from 4fdda779.
#[test]
fn deferred_files_match_the_forks_walkers_in_emission_order() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract/tests/extract");
    for (name, language) in [
        ("declarations.swift", Language::Swift),
        ("composition.swift", Language::Swift),
        ("deferred.c", Language::C),
        ("deferred.cpp", Language::Cpp),
        ("deferred.metal", Language::Cpp),
        ("conditional_class.cs", Language::Csharp),
        ("conditional_method.cs", Language::Csharp),
        ("recovered.rs", Language::Rust),
    ] {
        let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
        let kernel = extract_file(name, &source, language);
        assert!(matches!(kernel, Err(KernelError::Defer(_))), "{name} must defer: {kernel:?}");
        let golden = root.join("golden/defer_fallback").join(format!("{name}.json"));
        let expected: Value = serde_json::from_str(&std::fs::read_to_string(golden).unwrap()).unwrap();
        let actual = extract_language_source(name, &source, language).expect("walker fallback");
        assert_eq!(full_result(&actual), expected, "{name}");
    }
    crate::defer_corpus::compare_if_configured();
}

#[test]
fn clean_files_keep_the_kernel_result() {
    for (path, source, language) in [
        ("A.swift", "struct A { func f() -> Int { 1 } }\n", Language::Swift),
        ("a.c", "struct A { int n; };\n", Language::C),
        ("a.cpp", "class A { public: int n; };\n", Language::Cpp),
        ("C.cs", "namespace A.B; public class C { public int N { get; } }\n", Language::Csharp),
        ("sample.rb", "def f\n  foo!(bar())\nend\n", Language::Ruby),
        ("clean.rs", "struct A; impl A { fn f(&self) {} }\n", Language::Rust),
    ] {
        let kernel = extract_file(path, source, language).unwrap();
        let result = extract_language_source(path, source, language).unwrap();
        assert_eq!(full_result(&result), full_result(&kernel), "{path}");
    }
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
