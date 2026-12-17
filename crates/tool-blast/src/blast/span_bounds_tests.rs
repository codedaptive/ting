// codechi:test zut
use super::span_bounds::span_bounds;

#[test]
fn reads_start_and_end_lines() {
    assert_eq!(span_bounds("L3-L15"), Some((3, 15)));
}

#[test]
fn other_notations_have_no_bounds() {
    for span in ["3-15", "L3-15", "L3-L15x", "", "L-L2"] {
        assert_eq!(span_bounds(span), None, "{span}");
    }
}
