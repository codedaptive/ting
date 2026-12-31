// codechi:test zit
use super::explore_render_fixture_tests::range;
use super::*;
use crate::explore::session::ExploreLineRange;
#[test]
fn a_far_next_hop_keeps_the_definition_head_and_call_window() {
    let mut r = range(1, 500, 10.0);
    r.spine_call_line = Some(300);
    assert_eq!(
        spine_window_of(&r),
        [
            ExploreLineRange { start: 1, end: 5 },
            ExploreLineRange {
                start: 272,
                end: 328
            }
        ]
    );
}
