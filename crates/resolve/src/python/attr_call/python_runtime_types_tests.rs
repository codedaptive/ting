// codechi:test zut
use super::PYTHON_RUNTIME_TYPES;

// Fork name-matcher.ts:27839-27847.
#[test]
fn zut_runtime_types_include_builtins_typing_and_collections() {
    for name in ["list", "dict", "str", "int", "List", "Mapping", "Callable", "collections.Counter"] {
        assert!(PYTHON_RUNTIME_TYPES.contains(&name), "{name}");
    }
    assert!(!PYTHON_RUNTIME_TYPES.contains(&"Client"));
    assert!(!PYTHON_RUNTIME_TYPES.contains(&"Any"));
}
