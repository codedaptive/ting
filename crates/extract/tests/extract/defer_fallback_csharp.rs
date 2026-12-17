// codechi:test rit
//! Fork walker goldens from codegraph 1.6.2-sm.12 (4fdda779).
use super::defer_fallback::full_result;
use ::extract::{extract_file, extract_language_source};
use ::extract_base::KernelError;
use ::shared::Language;
use serde_json::Value;

fn check(name: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let kernel = extract_file(name, &source, Language::Csharp);
    assert!(matches!(kernel, Err(KernelError::Defer(_))), "fixture must defer: {kernel:?}");
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap()).unwrap();
    let actual = extract_language_source(name, &source, Language::Csharp);
    assert!(actual.is_ok(), "C# walker fallback must extract {name}: {actual:?}");
    assert_eq!(full_result(&actual.unwrap()), expected, "{name}");
}

#[test]
fn zit_deferred_conditional_class_matches_fork() { check("conditional_class.cs"); }

#[test]
fn zit_deferred_conditional_method_matches_fork() { check("conditional_method.cs"); }

#[test]
fn zit_clean_csharp_retains_kernel_result() {
    let source = "namespace A.B; public class C { public int N { get; } }\n";
    let kernel = extract_file("C.cs", source, Language::Csharp).unwrap();
    let result = extract_language_source("C.cs", source, Language::Csharp).unwrap();
    assert_eq!(full_result(&result), full_result(&kernel));
}
