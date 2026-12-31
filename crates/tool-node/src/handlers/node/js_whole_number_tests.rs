// codechi:test zut
use super::js_whole_number::js_whole_number;

#[test]
fn positive_numbers_are_floored_without_saturation() {
    assert_eq!(js_whole_number(Some(2.9)), Some(2.0));
    assert_eq!(js_whole_number(Some(0.5)), Some(0.0));
    assert_eq!(js_whole_number(Some(1e300)), Some(1e300));
    assert_eq!(js_whole_number(Some(f64::INFINITY)), Some(f64::INFINITY));
}

#[test]
fn nonpositive_nan_and_absent_numbers_are_absent() {
    for value in [None, Some(0.0), Some(-3.0), Some(f64::NEG_INFINITY), Some(f64::NAN)] {
        assert_eq!(js_whole_number(value), None);
    }
}
