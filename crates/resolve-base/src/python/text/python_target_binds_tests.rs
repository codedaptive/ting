// codechi:test zut
use super::python_target_binds;

// Fork name-matcher.ts:28177-28197.
#[test]
fn zut_target_binds_tuple_list_and_starred_name() {
    assert!(python_target_binds("a, (name, b)", "name"));
    assert!(python_target_binds("[name, b]", "name"));
    assert!(python_target_binds("*name", "name"));
}

#[test]
fn zut_target_does_not_bind_name_used_in_subscript_or_attribute() {
    assert!(!python_target_binds("d[name]", "name"));
    assert!(!python_target_binds("name.attr", "name"));
    assert!(!python_target_binds("name[key]", "name"));
    assert!(!python_target_binds("self.name", "name"));
}
