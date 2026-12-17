// codechi:test zut
// Fork 4fdda779 languages/dart.ts:327-330: the two bodiless constructor signature kinds.
use super::is_dart_bodiless_ctor::is_dart_bodiless_ctor;

#[test]
fn zut_const_and_redirecting_factory_signatures_are_bodiless() {
    assert!(is_dart_bodiless_ctor("constant_constructor_signature"));
    assert!(is_dart_bodiless_ctor("redirecting_factory_constructor_signature"));
}

#[test]
fn zut_other_constructor_signatures_are_not() {
    assert!(!is_dart_bodiless_ctor("constructor_signature"));
    assert!(!is_dart_bodiless_ctor("factory_constructor_signature"));
}
