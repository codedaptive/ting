// codechi:test zut
use super::declares_supertype::declares_supertype;

// Fork name-matcher.ts:14474-14481.
#[test]
fn zut_keywords_declare() {
    assert!(declares_supertype("A", Some(" class A extends B ")));
    assert!(declares_supertype("A", Some(" class A implements I ")));
    assert!(declares_supertype("A", Some(" class A with T ")));
}

#[test]
fn zut_cpp_base_list_declares() {
    assert!(declares_supertype("A", Some(" class A : public B ")));
}

#[test]
fn zut_scope_operator_does_not_declare() {
    assert!(!declares_supertype("A", Some(" class ns::A ")));
}

#[test]
fn zut_plain_header_does_not_declare() {
    assert!(!declares_supertype("A", Some(" class A ")));
    assert!(!declares_supertype("A", Some(" class Awith ")));
}

#[test]
fn zut_anonymous_or_unread_declares() {
    assert!(declares_supertype("<anonymous>", Some(" new Runnable() ")));
    assert!(declares_supertype("A", None));
}
