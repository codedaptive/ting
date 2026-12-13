use serde_json::json;

use tool_support_arguments::js_number::js_number;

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
fn radix_strings_round_once_to_even_and_infinity_must_be_spelled_exactly() {
    for (input, expected) in [
        (" 0x10 ", 16.0),
        ("0X1f", 31.0),
        ("0o20", 16.0),
        ("0b101", 5.0),
        ("0x20000000000001", 9_007_199_254_740_992.0),
        ("0x20000000000003", 9_007_199_254_740_996.0),
        ("0x200000000000011", 144_115_188_075_855_904.0),
        ("0x1000000000000000000000", 19_342_813_113_834_066_795_298_816.0),
        ("Infinity", f64::INFINITY),
        ("+Infinity", f64::INFINITY),
        ("-Infinity", f64::NEG_INFINITY),
    ] {
        assert_eq!(js_number(&json!(input)), expected, "{input}");
    }
    assert_eq!(js_number(&json!(format!("0x{}", "f".repeat(300)))), f64::INFINITY);
    for invalid in ["0x", "0x1g", "0o8", "0b2", "-0x10", "+0x10", "inf", "INF", "infinity", "nan", "NaN"] {
        assert!(js_number(&json!(invalid)).is_nan(), "{invalid}");
    }
}
