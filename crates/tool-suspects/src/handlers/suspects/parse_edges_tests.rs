// codechi:test zut
use super::parse_edges;
use serde_json::json;

#[test]
fn accepts_bom_before_edge_digits() {
    assert!(matches!(parse_edges(&json!("\u{FEFF}5")), Ok(5)));
}

#[test]
fn refuses_nel_after_edge_digits() {
    assert!(parse_edges(&json!("5\u{85}")).is_err());
}

#[test]
fn accepts_nonnegative_safe_integer_numbers_and_digit_strings() {
    for (input, expected) in [
        (json!(0), 0),
        (json!("0"), 0),
        (json!(5), 5),
        (json!(5.0), 5),
        (json!(" 5 "), 5),
        (json!("007"), 7),
        (json!(9007199254740991_u64), 9007199254740991),
        (json!("9007199254740991"), 9007199254740991),
    ] {
        assert!(matches!(parse_edges(&input), Ok(n) if n == expected), "{input}");
    }
}

#[test]
fn refuses_values_that_are_not_nonnegative_safe_integers() {
    for input in [
        json!(-1), json!(1.5), json!(9007199254740992_u64),
        json!("9007199254740992"), json!(""), json!(" "), json!("1e3"),
        json!("+5"), json!("0x10"), json!("all"), json!("ALL"),
        json!(" All "), json!(true), json!([]), json!({}),
    ] {
        assert!(parse_edges(&input).is_err(), "{input}");
    }
}
