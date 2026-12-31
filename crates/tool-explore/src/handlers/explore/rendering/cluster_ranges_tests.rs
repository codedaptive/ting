// codechi:test zit
use super::explore_render_fixture_tests::range;
use super::*;
#[test]
fn clusters_preserve_source_order_and_the_strongest_member() {
    let mut spine = range(6, 9, 10.0);
    spine.spine = true;
    spine.spine_call_line = Some(8);
    let c = cluster_ranges(&[range(1, 4, 1.0), spine, range(40, 50, 3.0)], 2);
    assert_eq!(c.len(), 2);
    assert_eq!((c[0].start, c[0].end, c[0].score), (1, 9, 11.0));
    assert!(c[0].has_spine);
    assert_eq!(c[0].spine_call_line, Some(8));
    assert_eq!(c[0].members.len(), 2);
}
