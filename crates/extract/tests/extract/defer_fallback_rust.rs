// codechi:test rit
//! Rust walker answer: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe: crates/extract/tests/extract/defer_recipe/README.md.
use serde_json::Value;
use ::extract::{extract_file, extract_language_source};
use ::extract_base::KernelError;
use ::shared::Language;
use super::defer_fallback::full_result;

#[test]
fn defer_fallback_rust_recovered_matches_fork() {
    let source = include_str!("fixtures/defer_fallback/recovered.rs");
    let kernel = extract_file("recovered.rs", source, Language::Rust);
    assert!(matches!(kernel, Err(KernelError::Defer(_))), "fixture must defer: {kernel:?}");
    let actual = extract_language_source("recovered.rs", source, Language::Rust);
    assert!(actual.is_ok(), "walker fallback: {actual:?}");
    let actual = actual.unwrap();
    let expected: Value = serde_json::from_str(include_str!("golden/defer_fallback/recovered.rs.json")).unwrap();
    assert_eq!(full_result(&actual), expected);
}

#[test]
fn defer_fallback_rust_clean_retains_kernel_result() {
    let source = "struct A; impl A { fn f(&self) {} }\n";
    let kernel = extract_file("clean.rs", source, Language::Rust).unwrap();
    let actual = extract_language_source("clean.rs", source, Language::Rust).unwrap();
    assert_eq!(full_result(&actual), full_result(&kernel));
}
