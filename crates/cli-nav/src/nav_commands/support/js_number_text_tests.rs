// codechi:test zut
use super::js_number_text;

#[test]
fn special_values_print_as_javascript_prints_them() {
    assert_eq!(js_number_text(f64::NAN), "NaN");
    assert_eq!(js_number_text(f64::INFINITY), "Infinity");
    assert_eq!(js_number_text(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(js_number_text(-0.0), "0");
    assert_eq!(js_number_text(0.0), "0");
}

#[test]
fn integers_below_1e21_print_in_plain_digits() {
    // Plain digits, but JavaScript's shortest round-tripping ones: 2^64 prints as 18446744073709552000.
    for (n, expected) in [
        (42.0, "42"),
        (-7.0, "-7"),
        (9007199254740992.0, "9007199254740992"),
        (18446744073709551616.0, "18446744073709552000"),
        (1e20, "100000000000000000000"),
        (-1e20, "-100000000000000000000"),
    ] {
        assert_eq!(js_number_text(n), expected, "{n}");
    }
}

#[test]
fn integers_from_1e21_print_in_exponent_form() {
    for (n, expected) in [
        (1e21, "1e+21"),
        (-1e21, "-1e+21"),
        (1e22, "1e+22"),
        (1.23e22, "1.23e+22"),
        (1.5e300, "1.5e+300"),
        (f64::MAX, "1.7976931348623157e+308"),
    ] {
        assert_eq!(js_number_text(n), expected, "{n}");
    }
}
