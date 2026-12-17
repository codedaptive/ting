// codechi:test zut
use super::js_parse_int;

#[test]
fn decimal_digits_up_to_the_first_non_digit() {
    for (text, expected) in [
        ("42", 42.0),
        ("007", 7.0),
        ("12abc", 12.0),
        ("1e3", 1.0),
        ("3.9", 3.0),
        ("0x10", 0.0),
        ("1 2", 1.0),
        ("+5", 5.0),
        ("-3", -3.0),
    ] {
        assert_eq!(js_parse_int(text), expected, "{text:?}");
    }
}

#[test]
fn rit_leading_javascript_whitespace_is_skipped_and_nothing_else() {
    assert_eq!(js_parse_int("  42"), 42.0);
    assert_eq!(js_parse_int("\n\t\u{0B}\u{0C}\r-3"), -3.0);
    assert_eq!(js_parse_int("\u{FEFF}\u{A0}\u{2028}\u{3000}7"), 7.0);
    // NEL is Unicode whitespace but not JavaScript's.
    assert!(js_parse_int("\u{85}1").is_nan());
}

#[test]
fn no_digit_is_nan() {
    for text in ["", " ", "abc", "-", "+", "+-1", "-+1", "- 1", "Infinity", "NaN", ".5", "\u{FF11}"] {
        assert!(js_parse_int(text).is_nan(), "{text:?}");
    }
}

#[test]
fn minus_zero_is_negative_zero() {
    let zero = js_parse_int("-0");
    assert_eq!(zero, 0.0);
    assert!(zero.is_sign_negative());
    assert!(!js_parse_int("0").is_sign_negative());
}

#[test]
fn huge_digit_strings_round_as_f64_and_overflow_to_infinity() {
    assert_eq!(js_parse_int("99999999999999999999"), 1e20);
    assert_eq!(js_parse_int("9007199254740993"), 9007199254740992.0);
    assert_eq!(js_parse_int("18446744073709551616"), 18446744073709551616.0);
    let long = format!("1{}", "0".repeat(400));
    assert_eq!(js_parse_int(&long), f64::INFINITY);
    assert_eq!(js_parse_int(&format!("-{long}")), f64::NEG_INFINITY);
    assert_eq!(js_parse_int(&format!("{long}x")), f64::INFINITY);
}
