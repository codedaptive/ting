// codechi:test zut
use super::test_support::normalized;
use ::shared::Language;
#[test]
fn ruby_symbols_only_name_methods_at_registration_sites() {
    assert_eq!(
        normalized(Language::Ruby, "method(:callback)", "call"),
        ["callback"]
    );
    assert_eq!(
        normalized(
            Language::Ruby,
            "before_action :authenticate",
            "simple_symbol"
        ),
        ["this.authenticate"]
    );
    assert!(normalized(Language::Ruby, "validates :name", "simple_symbol").is_empty());
}
