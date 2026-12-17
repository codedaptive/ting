// codechi:test zut
//! Fork `dart-libraries.ts:171-194`: `skipAnnotation`.

use super::skip_annotation::skip_annotation;

#[test]
fn dart_skips_an_annotation_with_arguments() {
    assert_eq!(skip_annotation("@TestOn('vm') library;", 0), 13);
}

#[test]
fn dart_skips_a_dotted_annotation_with_type_arguments() {
    assert_eq!(skip_annotation("@a.B<int>(1) x", 0), 12);
}

#[test]
fn dart_a_bare_annotation_ends_at_what_follows_its_name() {
    assert_eq!(skip_annotation("@JS import", 0), 4);
}
