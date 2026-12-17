// codechi:test zut
// Fork 4fdda779 languages/dart.ts:123: the three bodies a field declaration can sit in.
use super::is_dart_member_body::is_dart_member_body;

#[test]
fn zut_class_extension_and_enum_bodies_are_member_bodies() {
    assert!(["class_body", "extension_body", "enum_body"].into_iter().all(is_dart_member_body));
}

#[test]
fn zut_a_function_body_and_the_program_are_not() {
    assert!(!is_dart_member_body("function_body"));
    assert!(!is_dart_member_body("program"));
}
