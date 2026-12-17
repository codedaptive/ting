// codechi:test rit
//! Fork walker goldens: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe and fork-extract.js: crates/extract/tests/extract/defer_recipe/README.md.
use serde_json::Value;
use ::extract::{extract_file, extract_language_source};
use ::extract_base::KernelError;
use ::shared::Language;
use super::defer_fallback::full_result;

fn check(name: &str, language: Language) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback").join(name)).unwrap();
    let kernel = extract_file(name, &source, language);
    assert!(matches!(kernel, Err(KernelError::Defer(_))), "fixture must defer: {kernel:?}");
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback").join(format!("{name}.json"))).unwrap()).unwrap();
    let actual = extract_language_source(name, &source, language).expect("walker fallback");
    assert_eq!(full_result(&actual), expected, "{name}");
}

#[test]
fn u3_ccpp_deferred_c_matches_fork() { check("deferred.c", Language::C); }

#[test]
fn u3_ccpp_deferred_cpp_macro_method_matches_fork() { check("deferred.cpp", Language::Cpp); }

#[test]
fn u3_ccpp_deferred_metal_attributes_match_fork() { check("deferred.metal", Language::Cpp); }

#[test]
fn u3_ccpp_clean_c_retains_kernel_result() {
    let source = "struct A { int n; };\n";
    let kernel = extract_file("a.c", source, Language::C).unwrap();
    let result = extract_language_source("a.c", source, Language::C).unwrap();
    assert_eq!(full_result(&result), full_result(&kernel));
}

#[test]
fn u3_ccpp_clean_cpp_retains_kernel_result() {
    let source = "class A { public: int n; };\n";
    let kernel = extract_file("a.cpp", source, Language::Cpp).unwrap();
    let result = extract_language_source("a.cpp", source, Language::Cpp).unwrap();
    assert_eq!(full_result(&result), full_result(&kernel));
}
