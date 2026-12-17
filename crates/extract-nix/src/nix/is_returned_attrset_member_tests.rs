// codechi:test zit
use super::is_returned_attrset_member;
use super::test_support::with_node;

fn exported(source: &str, binding: &str) -> bool {
    with_node(source, "binding", binding, is_returned_attrset_member)
}

/// Fork __tests__/extraction.test.ts:441-466.
const RETURNED: &str = "{ lib, stdenv }:\nlet\n  localValue = 10;\nin\n{\n  exported = localValue;\n  nested = {\n    privateNested = true;\n  };\n}\n";

#[test]
fn a_member_of_the_returned_set_is_exported() {
    assert!(exported(RETURNED, "exported"));
    assert!(exported(RETURNED, "nested"));
}

#[test]
fn a_let_binding_and_a_nested_member_are_not() {
    assert!(!exported(RETURNED, "localValue"));
    assert!(!exported(RETURNED, "privateNested"));
}

#[test]
fn a_set_in_a_formal_default_is_not_returned() {
    assert!(!exported("{ a ? { b = 1; } }: a", "b"));
}

#[test]
fn a_binding_outside_any_set_is_not() {
    assert!(!exported("let a = 1; in a", "a"));
}
