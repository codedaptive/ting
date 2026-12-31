// codechi:test zut
//! The broad shared list stays distinct from typed-owner std methods.

use super::rust_std_method_name::rust_std_method_name;

#[test]
fn u3_shared_std_names_require_owner_evidence_but_common_project_names_do_not() {
    for name in [
        "unwrap_unchecked",
        "as_deref",
        "step_by",
        "with_capacity",
        "fetch_add",
        "current_dir",
        "failure",
    ] {
        assert!(rust_std_method_name(name), "{name}");
    }
    for name in [
        "get", "set", "insert", "next", "call", "read", "arg", "env", "Len",
    ] {
        assert!(!rust_std_method_name(name), "{name}");
    }
}
