// codechi:test rit
use super::{extract_language_source, extract_language_source_with};
use ::extract_base::{ExtractCancel, KernelError};
use ::shared::{ExtractionResult, Language, NodeKind};

const PYTHON: (&str, &str, Language) = ("a.py", "def f():\n    pass\n", Language::Python);
const ERLANG: (&str, &str, Language) = ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang);
const VUE: (&str, &str, Language) = ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue);
const SWIFT: (&str, &str, Language) = ("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift);

fn assert_cancelled((path, source, language): (&str, &str, Language)) {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_language_source_with(path, source, language, &cancel), Err(KernelError::Cancelled));
}

fn never_cancelled((path, source, language): (&str, &str, Language)) -> ExtractionResult {
    let result = extract_language_source_with(path, source, language, &ExtractCancel::new());
    result.unwrap_or_else(|err| panic!("{path}: {err:?}"))
}

fn node_list(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().map(|n| (n.kind, n.name.as_str())).collect()
}

#[test]
fn set_token_cancels_kernel_python() { assert_cancelled(PYTHON); }

#[test]
fn set_token_cancels_walker_erlang() { assert_cancelled(ERLANG); }

#[test]
fn set_token_cancels_markup_vue() { assert_cancelled(VUE); }

#[test]
fn set_token_cancels_deferred_swift() { assert_cancelled(SWIFT); }

#[test]
fn unset_token_preserves_python_result() {
    assert_eq!(node_list(&never_cancelled(PYTHON)), [(NodeKind::File, "a.py"), (NodeKind::Function, "f")]);
}

#[test]
fn unset_token_preserves_erlang_result() {
    assert_eq!(
        node_list(&never_cancelled(ERLANG)),
        [(NodeKind::File, "m.erl"), (NodeKind::Namespace, "m"), (NodeKind::Function, "f")]
    );
}

#[test]
fn unset_token_preserves_vue_result() {
    assert_eq!(node_list(&never_cancelled(VUE)), [(NodeKind::File, "App.vue"), (NodeKind::Component, "App")]);
}

/// The kernel defers this source; `Ok` shows the walker ran. The walker yields no node for the unclosed
/// `func f(`, so the file node stands alone.
#[test]
fn unset_token_preserves_deferred_swift_result() {
    assert_eq!(node_list(&never_cancelled(SWIFT)), [(NodeKind::File, "routes.swift")]);
}

#[test]
fn unset_token_preserves_go_defer() {
    let source = "package broken\nfunc f( {\n";
    let expected = extract_language_source("broken.go", source, Language::Go);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    assert_eq!(extract_language_source_with("broken.go", source, Language::Go, &ExtractCancel::new()), expected);
}

fn assert_same_extraction(mut actual: ExtractionResult, mut expected: ExtractionResult) {
    for node in actual.nodes.iter_mut().chain(expected.nodes.iter_mut()) {
        node.updated_at = 0;
    }
    assert_eq!(actual.nodes, expected.nodes);
    assert_eq!(actual.edges, expected.edges);
    assert_eq!(actual.unresolved_references, expected.unresolved_references);
    assert_eq!(actual.errors, expected.errors);
}

#[test]
fn clean_rust_appends_macro_calls_after_kernel_refs() {
    let source = "fn owner() {\n    outside();\n    m!(inside());\n}\n";
    let kernel = crate::extract_file("clean.rs", source, Language::Rust).unwrap();
    let actual = extract_language_source_with("clean.rs", source, Language::Rust, &ExtractCancel::new()).unwrap();
    assert_eq!(&actual.unresolved_references[..kernel.unresolved_references.len()], kernel.unresolved_references);
    let appended = &actual.unresolved_references[kernel.unresolved_references.len()..];
    assert_eq!(appended.len(), 1);
    assert_eq!((appended[0].reference_name.as_str(), appended[0].line, appended[0].column), ("inside", 3, 7));
}

#[test]
fn deferred_rust_walker_also_appends_macro_calls() {
    let source = "fn owner() { m!(recovered()); }\nfn broken( {\n";
    assert!(matches!(crate::extract_file("deferred.rs", source, Language::Rust), Err(KernelError::Defer(_))));
    let result = extract_language_source_with("deferred.rs", source, Language::Rust, &ExtractCancel::new()).unwrap();
    let calls: Vec<_> = result.unresolved_references.iter().filter(|r| r.reference_name == "recovered").collect();
    assert_eq!(calls.len(), 1);
    assert_eq!((calls[0].line, calls[0].column), (1, 16));
}

fn assert_route_handlers_once(source: &str) {
    let result = extract_language_source("routes.rs", source, Language::Rust).unwrap();
    for name in ["index_h", "health_h", "not_found_h"] {
        let refs: Vec<_> = result.unresolved_references.iter().filter(|r| r.reference_name == name).collect();
        assert_eq!(refs.len(), 1, "{name}: {:?}", result.unresolved_references);
        assert_eq!(refs[0].reference_kind, ::shared::ReferenceKind::Edge(::shared::EdgeKind::References));
    }
}

#[test]
fn clean_rust_route_and_catcher_handlers_appear_once() {
    let source = "fn mount() { routes![index_h, health_h]; catchers![not_found_h]; }";
    assert!(crate::extract_file("routes.rs", source, Language::Rust).is_ok());
    assert_route_handlers_once(source);
}

#[test]
fn deferred_rust_route_and_catcher_handlers_appear_once() {
    let source = "fn mount() { routes![index_h, health_h]; catchers![not_found_h]; }\nfn broken( {";
    assert!(matches!(crate::extract_file("routes.rs", source, Language::Rust), Err(KernelError::Defer(_))));
    assert_route_handlers_once(source);
}

#[test]
fn ruby_macro_shaped_syntax_is_unchanged() {
    let source = "def f\n  foo!(bar())\nend\n";
    let kernel = crate::extract_file("sample.rb", source, Language::Ruby).unwrap();
    let actual = extract_language_source_with("sample.rb", source, Language::Ruby, &ExtractCancel::new()).unwrap();
    assert_same_extraction(actual, kernel);
}

#[test]
fn rust_without_macro_calls_is_unchanged() {
    let source = "fn owner() { outside(); }\n";
    let kernel = crate::extract_file("plain.rs", source, Language::Rust).unwrap();
    let actual = extract_language_source_with("plain.rs", source, Language::Rust, &ExtractCancel::new()).unwrap();
    assert_same_extraction(actual, kernel);
}
