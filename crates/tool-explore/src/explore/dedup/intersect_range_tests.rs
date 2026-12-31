// codechi:test zut
use super::*;
use crate::explore::session::*;
#[test]
fn intersects_at_boundaries() {
    assert_eq!(
        intersect_range(
            ExploreLineRange { start: 5, end: 10 },
            &[ExploreLineRange { start: 1, end: 5 }]
        ),
        vec![ExploreLineRange { start: 5, end: 5 }]
    );
}
