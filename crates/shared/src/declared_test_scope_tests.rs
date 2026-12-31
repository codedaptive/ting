// codechi:test zut
use super::declared_test_scope::DeclaredTests;
use crate::is_test_path;
use std::collections::HashSet;

#[test]
fn declarations_are_local_to_one_index_read() {
    let path = "src/check.rs";
    assert!(!is_test_path(path));
    {
        let _outer = DeclaredTests::enter([path.to_string()].into());
        assert!(is_test_path(path));
        {
            let _inner = DeclaredTests::enter(HashSet::new());
            assert!(!is_test_path(path));
            assert!(is_test_path("tests/check.rs"));
        }
        assert!(is_test_path(path));
    }
    assert!(!is_test_path(path));
}
