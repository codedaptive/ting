// codechi:test rit
use super::is_rust_associated_item::is_rust_associated_item;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn an_items_qualifier_says_it_belongs_to_a_type() {
    let assoc = node("a", NodeKind::TypeAlias, "Err", "ValueHint::Err", "a.rs", Language::Rust, 1);
    let module = node("m", NodeKind::TypeAlias, "Result", "Result", "a.rs", Language::Rust, 1);
    let method = node("f", NodeKind::Method, "f", "S::f", "a.rs", Language::Rust, 1);
    assert!(is_rust_associated_item(&assoc));
    assert!(!is_rust_associated_item(&module));
    assert!(!is_rust_associated_item(&method));
}
