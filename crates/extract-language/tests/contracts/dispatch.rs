use extract_language::{extract_language_source, extract_language_source_with};
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::Language;

const PYTHON: (&str, &str, Language) = ("a.py", "def f():\n    pass\n", Language::Python);
const ERLANG: (&str, &str, Language) = ("m.erl", "-module(m).\nf() -> ok.\n", Language::Erlang);
const VUE: (&str, &str, Language) = ("App.vue", "<template><div>Hello</div></template>\n", Language::Vue);
const SWIFT: (&str, &str, Language) = ("Sources/App/routes.swift", "app.get(\"todos\", use: index)\nfunc f( {\n", Language::Swift);

fn assert_cancelled((path, source, language): (&str, &str, Language)) {
    let cancel = ExtractCancel::new();
    cancel.set();
    assert_eq!(extract_language_source_with(path, source, language, &cancel), Err(KernelError::Cancelled));
}

#[test]
fn cancellation_precedes_language_dispatch() {
    for source in [PYTHON, ERLANG, VUE, SWIFT] {
        assert_cancelled(source);
    }
}

#[test]
fn unset_token_preserves_go_defer() {
    let source = "package broken\nfunc f( {\n";
    let expected = extract_base::kernel_parse::extract_file("broken.go", source, Language::Go);
    assert!(matches!(expected, Err(KernelError::Defer(_))), "{expected:?}");
    assert_eq!(extract_language_source_with("broken.go", source, Language::Go, &ExtractCancel::new()), expected);
}

#[test]
fn clean_rust_appends_macro_calls_after_kernel_refs() {
    let source = "fn owner() {\n    outside();\n    m!(inside());\n}\n";
    let kernel = extract_base::kernel_parse::extract_file("clean.rs", source, Language::Rust).unwrap();
    let actual = extract_language_source_with("clean.rs", source, Language::Rust, &ExtractCancel::new()).unwrap();
    assert_eq!(&actual.unresolved_references[..kernel.unresolved_references.len()], kernel.unresolved_references);
    let appended = &actual.unresolved_references[kernel.unresolved_references.len()..];
    assert_eq!(appended.len(), 1);
    assert_eq!((appended[0].reference_name.as_str(), appended[0].line, appended[0].column), ("inside", 3, 7));
}

#[test]
fn deferred_rust_walker_also_appends_macro_calls() {
    let source = "fn owner() { m!(recovered()); }\nfn broken( {\n";
    assert!(matches!(extract_base::kernel_parse::extract_file("deferred.rs", source, Language::Rust), Err(KernelError::Defer(_))));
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
        assert_eq!(refs[0].reference_kind, ::shared_model::ReferenceKind::Edge(::shared_model::EdgeKind::References));
    }
}

#[test]
fn clean_and_deferred_rust_emit_each_route_and_catcher_once() {
    let source = "fn mount() { routes![index_h, health_h]; catchers![not_found_h]; }";
    assert!(extract_base::kernel_parse::extract_file("routes.rs", source, Language::Rust).is_ok());
    assert_route_handlers_once(source);
    let source = "fn mount() { routes![index_h, health_h]; catchers![not_found_h]; }\nfn broken( {";
    assert!(matches!(extract_base::kernel_parse::extract_file("routes.rs", source, Language::Rust), Err(KernelError::Defer(_))));
    assert_route_handlers_once(source);
}
