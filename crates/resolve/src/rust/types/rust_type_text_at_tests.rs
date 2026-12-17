// codechi:test zut
use super::rust_type_text_at;

#[test]
fn nested_commas_are_not_field_separators() {
    assert_eq!(
        rust_type_text_at(" HashMap<K, (V, U)>, next: X"),
        "HashMap<K, (V, U)>"
    );
    assert_eq!(rust_type_text_at("Pin<Box<T>>, cx: C"), "Pin<Box<T>>");
}

#[test]
fn a_return_arrow_closes_no_generic_bracket() {
    assert_eq!(rust_type_text_at("Box<fn() -> T>, other"), "Box<fn() -> T>");
    assert_eq!(rust_type_text_at("Sleep)"), "Sleep");
}
