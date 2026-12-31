// codechi:test zut
use super::is_pascal_case::is_pascal_case;

// `/^[A-Z][a-zA-Z0-9]*$/`, 4fdda779 frameworks/react.ts:2374-2376.

#[test]
fn capital_then_letters_and_digits() {
    assert!(is_pascal_case("Page"));
    assert!(is_pascal_case("P"));
    assert!(is_pascal_case("Page2"));
}

#[test]
fn lower_case_start_is_not() {
    assert!(!is_pascal_case("page"));
}

#[test]
fn underscore_or_dollar_is_not() {
    assert!(!is_pascal_case("Page_1"));
    assert!(!is_pascal_case("Page$"));
}

#[test]
fn empty_or_past_ascii_is_not() {
    assert!(!is_pascal_case(""));
    assert!(!is_pascal_case("Pag\u{e9}"));
}
