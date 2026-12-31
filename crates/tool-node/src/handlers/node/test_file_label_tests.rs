// codechi:test zut
use super::test_file_label::test_file_label;

#[test]
fn typescript_test_path_has_label() {
    assert_eq!(test_file_label("tests/devtools.test.tsx"), " · test file");
}

#[test]
fn go_test_path_has_label() {
    assert_eq!(test_file_label("src/foo_test.go"), " · test file");
}

#[test]
fn rust_source_path_has_no_label() {
    assert_eq!(test_file_label("src/commands/mod.rs"), "");
}

#[test]
fn latest_kotlin_source_path_has_no_label() {
    assert_eq!(test_file_label("src/latest.kt"), "");
}
