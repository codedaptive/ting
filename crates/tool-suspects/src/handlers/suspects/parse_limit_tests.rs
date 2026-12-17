// codechi:test zut
use super::parse_limit;
use serde_json::json;

#[test]
fn accepts_bom_before_limit_digits() {
    assert!(matches!(parse_limit(&json!("\u{FEFF}5")), Ok(Some(5))));
}

#[test]
fn refuses_nel_after_limit_digits() {
    assert!(parse_limit(&json!("5\u{85}")).is_err());
}

#[test]
fn accepts_bom_before_all() {
    assert!(matches!(parse_limit(&json!("\u{FEFF}all")), Ok(None)));
}

#[test]
fn refuses_nel_after_all() {
    assert!(parse_limit(&json!("all\u{85}")).is_err());
}

#[test]
fn accepts_positive_safe_integer_numbers_and_digit_strings() {
    for (input, expected) in [
        (json!(5), 5),
        (json!(5.0), 5),
        (json!(" 5 "), 5),
        (json!("007"), 7),
        (json!(9007199254740991_u64), 9007199254740991),
        (json!("9007199254740991"), 9007199254740991),
    ] {
        assert!(matches!(parse_limit(&input), Ok(Some(n)) if n == expected), "{input}");
    }
}

#[test]
fn accepts_all_case_insensitively_after_trimming() {
    for input in [json!("all"), json!("ALL"), json!(" All ")] {
        assert!(matches!(parse_limit(&input), Ok(None)), "{input}");
    }
}

#[test]
fn refuses_values_that_are_not_positive_safe_integers_or_all() {
    for input in [
        json!(0), json!(-1), json!(1.5), json!(9007199254740992_u64),
        json!("9007199254740992"), json!(""), json!(" "), json!("1e3"),
        json!("+5"), json!("0x10"), json!(true), json!([]), json!({}),
    ] {
        assert!(parse_limit(&input).is_err(), "{input}");
    }
}
