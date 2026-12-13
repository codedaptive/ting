use cli_nav_support::js_slice_end;

#[test]
fn slice_bounds_truncate_count_back_and_clamp_to_the_list() {
    assert_eq!(js_slice_end(3, f64::NAN), 0);
    assert_eq!(js_slice_end(3, -0.0), 0);
    for (end, expected) in [(-1.0, 2), (-2.0, 1), (-3.0, 0), (-5.0, 0), (-1e20, 0), (f64::NEG_INFINITY, 0)] {
        assert_eq!(js_slice_end(3, end), expected, "{end}");
    }
    assert_eq!(js_slice_end(0, -1.0), 0);
    assert_eq!(js_slice_end(0, 5.0), 0);
    assert_eq!(js_slice_end(3, 2.7), 2);
    assert_eq!(js_slice_end(3, -1.5), 2);
    assert_eq!(js_slice_end(3, -0.5), 0);
}
