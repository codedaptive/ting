// codechi:test zut
use super::binding_element_at::binding_element_at;

#[test]
fn elements_of_binding_patterns_bind() {
    // 4fdda779 callback-synthesizer.ts:2433-2460: `{ Name }`, `{ key: Name }`, `[...Name]`.
    assert!(binding_element_at("const { A, B } = x;", 8, 1));
    assert!(binding_element_at("const { A, B } = x;", 11, 1));
    assert!(binding_element_at("({ a: A }) => 1", 6, 1));
    assert!(binding_element_at("const [...R] = x", 10, 1));
}

#[test]
fn keys_members_and_arguments_do_not_bind() {
    // 4fdda779 callback-synthesizer.ts:2442-2447: a key ends at `:`, any `.` but a rest's reads a member.
    assert!(!binding_element_at("({ a: A }) => 1", 3, 1));
    assert!(!binding_element_at("const [a.R] = x", 9, 1));
    assert!(!binding_element_at("f(A)", 2, 1));
}
