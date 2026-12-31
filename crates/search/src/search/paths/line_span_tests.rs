// codechi:test zut
//! `line_span`.

use super::line_span::line_span;

#[test]
fn orders_the_ends_and_rejects_zero_and_huge_numbers() {
    assert_eq!(line_span("12", None), Some((12, 12)));
    assert_eq!(line_span("40", Some("12")), Some((12, 40)));
    assert_eq!(line_span("007", Some("9")), Some((7, 9)));
    assert_eq!(line_span("0", None), None);
    assert_eq!(line_span("1", Some("0")), None);
    assert_eq!(line_span("1000000", None), Some((1_000_000, 1_000_000)));
    assert_eq!(line_span("1000001", None), None);
    assert_eq!(line_span("99999999999999999999999", None), None);
}
