// codechi:test zut
use super::safe_integer::safe_integer;
use serde_json::json;

#[test]
fn reads_whole_numbers_and_trimmed_digit_strings() {
    for (input, expected) in [
        (json!(0), 0),
        (json!(-0.0), 0),
        (json!(5.0), 5),
        (json!(42), 42),
        (json!("\t42\n"), 42),
        (json!("0007"), 7),
        (json!(9007199254740991_u64), 9007199254740991),
        (json!(9007199254740991.0), 9007199254740991),
        (json!("9007199254740991"), 9007199254740991),
    ] {
        assert_eq!(safe_integer(&input), Some(expected), "{input}");
    }
}

#[test]
fn refuses_unsafe_negative_fractional_and_non_numeric_values() {
    for input in [
        json!(-1), json!(-1.0), json!(0.5), json!(9007199254740992_u64), json!(9007199254740992.0),
        json!("9007199254740992"), json!("99999999999999999999999"), json!("-1"), json!("1.0"),
        json!("1 2"), json!("٣"), json!(null), json!(false), json!([1]), json!({"n": 1}),
    ] {
        assert_eq!(safe_integer(&input), None, "{input}");
    }
}
