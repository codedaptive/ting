// codechi:test zut
use super::js_number_string;

#[test]
fn integers_and_decimals_are_written_plainly() {
    assert_eq!(js_number_string(5.0), "5");
    assert_eq!(js_number_string(100.0), "100");
    assert_eq!(js_number_string(1.5), "1.5");
    assert_eq!(js_number_string(-2.25), "-2.25");
    assert_eq!(js_number_string(123456789012.0), "123456789012");
    assert_eq!(js_number_string(0.1 + 0.2), "0.30000000000000004");
}

#[test]
fn small_and_large_numbers_switch_to_exponent_form_where_javascript_does() {
    assert_eq!(js_number_string(0.000001), "0.000001");
    assert_eq!(js_number_string(0.0000001), "1e-7");
    assert_eq!(js_number_string(1.5e-7), "1.5e-7");
    assert_eq!(js_number_string(1e20), "100000000000000000000");
    assert_eq!(js_number_string(1e21), "1e+21");
    assert_eq!(js_number_string(1.25e30), "1.25e+30");
}

#[test]
fn zeros_and_the_special_values() {
    assert_eq!(js_number_string(0.0), "0");
    assert_eq!(js_number_string(-0.0), "0");
    assert_eq!(js_number_string(f64::INFINITY), "Infinity");
    assert_eq!(js_number_string(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(js_number_string(f64::NAN), "NaN");
}
