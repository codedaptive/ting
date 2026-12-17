// codechi:test zit
use super::*;
#[test]
fn membership_is_inclusive() {
    let r = [ExploreLineRange { start: 10, end: 20 }];
    assert!(ranges_cover(&r, 10));
    assert!(ranges_cover(&r, 20));
    assert!(!ranges_cover(&r, 21));
}
