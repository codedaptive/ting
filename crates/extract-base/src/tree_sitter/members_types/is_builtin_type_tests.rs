// codechi:test zut
use super::is_builtin_type::is_builtin_type;

#[test]
fn u1_sibling_builtin_table_is_case_sensitive() { assert!(is_builtin_type("String")); assert!(!is_builtin_type("STRING")); }
