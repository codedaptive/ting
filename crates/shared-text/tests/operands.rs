use shared_text::{as_strs, negative_number, posix_normalize, utf16_prefix};

#[test]
fn borrowed_ids_preserve_order_and_repetitions() {
    assert!(as_strs(&[]).is_empty());
    let ids = ["z", "", "🌿", "z"].map(String::from);
    let borrowed = as_strs(&ids);
    assert_eq!(borrowed, ["z", "", "🌿", "z"]);
    assert!(std::ptr::eq(borrowed[0], ids[0].as_str()));
}

#[test]
fn decimal_operands_are_distinct_from_options() {
    for value in ["-0", "-001", "-.2", "-1.5", "-.5e-2", "-1e2", "-0e+3"] {
        assert!(negative_number(value), "{value}");
    }
    for value in ["", "-", "+2", "1", "-.", "-1.", "-e1", "-1E2", "-2e-", "-1e", "-1e1e1",
                  "--1", "-0x1", "-NaN", "-Infinity", "-１", "-2 "] {
        assert!(!negative_number(value), "{value}");
    }
}

#[test]
fn empty_and_oversized_inputs() {
    assert_eq!(posix_normalize(""), ".");
    assert_eq!(utf16_prefix("🌿", 0), "");
    assert_eq!(utf16_prefix("", 1), "");
    assert_eq!(utf16_prefix("a🌿", 50), "a🌿");
}

#[test]
fn numeric_settings_keep_their_own_trimming_and_limits() {
    use shared_text::parse_numeric_literal as parse;
    for literal in ["0x10", "0X10", "0o20", "0O20", "0b10000", "0B10000", "+16", "1.6e1"] {
        assert_eq!(parse(literal), Some(16.0));
    }
    for bad in ["", " 1", "1 ", "0x", "0b2", "0o8", "0xg", "-0x10", "😀"] {
        assert_eq!(parse(bad), None);
    }
    assert_eq!(parse("-.5"), Some(-0.5));
    assert_eq!(parse("1e999"), Some(f64::INFINITY));
    assert!(parse("NaN").unwrap().is_nan());
}
