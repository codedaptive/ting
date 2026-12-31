// codechi:test zit
use super::*;
use crate::explore::session::*;
#[test]
fn pointer_spans_are_bounded() {
    let r = (1..=6)
        .map(|i| ExploreLineRange {
            start: i * 10,
            end: i * 10,
        })
        .collect::<Vec<_>>();
    assert_eq!(format_spans(&r), "L10, L20, L30, L40, +2 more spans");
}
