// codechi:test zut
use super::line_suffix::line_suffix;

#[test]
fn a_line_is_a_colon_suffix_and_line_zero_is_none() {
    assert_eq!(line_suffix(12), ":12");
    assert_eq!(line_suffix(0), "");
}
