// codechi:test zut
use super::PYTHON_BUILT_IN_METHODS;

// Fork index.ts:154-162: write and get are built-in methods, but send is not.
#[test]
fn zut_builtin_methods_membership() {
    assert!(PYTHON_BUILT_IN_METHODS.contains(&"write"));
    assert!(PYTHON_BUILT_IN_METHODS.contains(&"get"));
    assert!(!PYTHON_BUILT_IN_METHODS.contains(&"send"));
}
