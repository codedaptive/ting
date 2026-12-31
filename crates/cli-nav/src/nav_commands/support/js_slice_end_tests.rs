// codechi:test zut
use super::js_slice_end;

#[test]
fn an_end_within_the_list_is_kept_and_one_past_it_is_the_length() {
    for (end, expected) in [(0.0, 0), (1.0, 1), (2.0, 2), (3.0, 3), (4.0, 3), (1e20, 3), (f64::INFINITY, 3)] {
        assert_eq!(js_slice_end(3, end), expected, "{end}");
    }
}

#[test]
fn nan_and_negative_zero_are_zero() {
    assert_eq!(js_slice_end(3, f64::NAN), 0);
    assert_eq!(js_slice_end(3, -0.0), 0);
}

#[test]
fn a_negative_end_counts_back_from_the_length_and_stops_at_zero() {
    for (end, expected) in [(-1.0, 2), (-2.0, 1), (-3.0, 0), (-5.0, 0), (-1e20, 0), (f64::NEG_INFINITY, 0)] {
        assert_eq!(js_slice_end(3, end), expected, "{end}");
    }
    assert_eq!(js_slice_end(0, -1.0), 0);
    assert_eq!(js_slice_end(0, 5.0), 0);
}

#[test]
fn a_fraction_is_truncated_toward_zero_first() {
    assert_eq!(js_slice_end(3, 2.7), 2);
    assert_eq!(js_slice_end(3, -1.5), 2);
    assert_eq!(js_slice_end(3, -0.5), 0);
}
