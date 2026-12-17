// codechi:test zut
use super::dart_simple_type_name;

#[test]
fn zut_dart_simple_type_name_strips_prefix_type_arguments_and_nullable_marker() {
    assert_eq!(dart_simple_type_name("p.Foo<Bar>?"), Some("Foo".to_owned()));
}

#[test]
fn zut_dart_simple_type_name_rejects_non_identifiers() {
    assert_eq!(dart_simple_type_name("p.123"), None);
    assert_eq!(dart_simple_type_name(""), None);
}
