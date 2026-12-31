// codechi:test zit
use super::is_test_only::is_test_only;
use crate::test_support::{hit, module};

#[test]
fn every_file_a_test_file_is_test_only() {
    let m = module("t", vec![hit("a", "tests/a.rs"), hit("b", "src/b.test.ts")]);
    assert!(is_test_only(&m));
}

#[test]
fn one_source_file_is_not_test_only() {
    let m = module("t", vec![hit("a", "tests/a.rs"), hit("b", "src/b.rs")]);
    assert!(!is_test_only(&m));
}

#[test]
fn a_module_without_files_is_not_test_only() {
    assert!(!is_test_only(&module("t", vec![])));
}
