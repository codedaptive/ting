// codechi:test zut
use super::PYTHON_BUILT_IN_TYPES;

// Fork index.ts:149-152: bytes is a built-in type, but send is not.
#[test]
fn zut_builtin_types_membership() {
    assert!(PYTHON_BUILT_IN_TYPES.contains(&"bytes"));
    assert!(!PYTHON_BUILT_IN_TYPES.contains(&"send"));
}
