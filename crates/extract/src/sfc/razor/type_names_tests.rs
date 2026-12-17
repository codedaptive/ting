// codechi:test zut
use super::type_names;

#[test]
fn the_base_type_and_its_arguments_by_last_segment() {
    assert_eq!(type_names(b"Bar<Foo, App.Models.Baz>"), ["Bar", "Foo", "Baz"]);
    assert_eq!(type_names(b"LoginViewModel"), ["LoginViewModel"]);
}

#[test]
fn lowercase_names_and_odd_characters_drop_out() {
    assert_eq!(type_names(b"List<int>"), ["List"]);
    assert!(type_names(b"dynamic").is_empty());
    assert!(type_names(b"Foo[]").is_empty());
    assert!(type_names(b"").is_empty());
}
