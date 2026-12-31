// codechi:test zit
use super::is_test_code;
use crate::graph::test_support::node;
use ::shared::{Language, NodeKind};

const SOURCE: &str = "#[cfg(test)]\nmod tests {\n    fn helper() {}\n}";

#[test]
fn zut_test_file_is_test_code() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/foo.test.ts", Language::Typescript, 1);
    assert!(is_test_code(&n, None));
}

#[test]
fn zut_test_qualified_name_is_test_code() {
    let n = node("1", NodeKind::Function, "helper", "tests::helper", "src/lib.rs", Language::Rust, 1);
    assert!(is_test_code(&n, None));
}

#[test]
fn zut_rust_node_inside_cfg_test_module_is_test_code_with_source() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.rs", Language::Rust, 3);
    assert!(is_test_code(&n, Some(SOURCE)));
}

#[test]
fn zut_rust_node_without_source_does_not_infer_cfg_test_module() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.rs", Language::Rust, 3);
    assert!(!is_test_code(&n, None));
}

#[test]
fn zut_non_rust_node_does_not_use_rust_cfg_source() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.py", Language::Python, 3);
    assert!(!is_test_code(&n, Some(SOURCE)));
}

#[test]
fn zut_plain_production_rust_node_is_not_test_code() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.rs", Language::Rust, 1);
    assert!(!is_test_code(&n, Some("fn helper() {}")));
}
