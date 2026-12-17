// codechi:test zut
use serde_json::json;

use super::js_number::js_number;

#[test]
fn numbers_booleans_and_strings_read_as_javascript_reads_them() {
    assert_eq!(js_number(&json!(3.5)), 3.5);
    assert_eq!(js_number(&json!(true)), 1.0);
    assert_eq!(js_number(&json!(false)), 0.0);
    assert_eq!(js_number(&json!(" 12 ")), 12.0);
    assert_eq!(js_number(&json!("")), 0.0);
    assert!(js_number(&json!("twelve")).is_nan());
    assert!(js_number(&json!(null)).is_nan());
    assert!(js_number(&json!({"a": 1})).is_nan());
}

#[test]
fn js_number_reads_unsigned_radix_prefixes() {
    for (input, expected) in [
        ("0x10", 16.0),
        ("0X1f", 31.0),
        ("0o20", 16.0),
        ("0b101", 5.0),
        (" 0x10 ", 16.0),
        ("0x20000000000001", 9_007_199_254_740_992.0),
    ] {
        assert_eq!(js_number(&json!(input)), expected, "{input}");
    }
}

#[test]
fn js_number_rounds_radix_integer_once() {
    assert_eq!(
        js_number(&json!("0x200000000000011")),
        144_115_188_075_855_904.0,
        "0x200000000000011"
    );
}

#[test]
fn js_number_rounds_radix_integer_ties_to_even() {
    for (input, expected) in [
        ("0x20000000000001", 9_007_199_254_740_992.0),
        ("0x20000000000003", 9_007_199_254_740_996.0),
    ] {
        assert_eq!(js_number(&json!(input)), expected, "{input}");
    }
}

#[test]
fn js_number_reads_exact_large_radix_integer() {
    assert_eq!(js_number(&json!("0x1000000000000000000000")), 19_342_813_113_834_066_795_298_816.0);
}

#[test]
fn js_number_overflows_large_radix_integer_to_infinity() {
    assert_eq!(js_number(&json!(format!("0x{}", "f".repeat(300)))), f64::INFINITY);
}

#[test]
fn js_number_rejects_invalid_or_signed_radix_strings() {
    for input in ["0x", "0x1g", "0o8", "0b2", "-0x10", "+0x10"] {
        assert!(js_number(&json!(input)).is_nan(), "{input}");
    }
}

#[test]
fn js_number_rejects_non_javascript_infinity_and_nan_spellings() {
    for input in ["inf", "INF", "infinity", "nan", "NaN"] {
        assert!(js_number(&json!(input)).is_nan(), "{input}");
    }
}

#[test]
fn js_number_accepts_exact_javascript_infinity_spellings() {
    for (input, expected) in [
        ("Infinity", f64::INFINITY),
        ("+Infinity", f64::INFINITY),
        ("-Infinity", f64::NEG_INFINITY),
    ] {
        assert_eq!(js_number(&json!(input)), expected, "{input}");
    }
}
