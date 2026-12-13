use tool_explore_dedup::*;
use tool_explore_session::*;
#[test]
fn subtracts_at_u32_boundary_without_overflow() {
    let r = ExploreLineRange { start: 1, end: u32::MAX };
    assert!(subtract_range(r, &[r]).is_empty());
}

#[test]
fn intersection_keeps_shared_endpoints_beyond_the_history_cap() {
    let served = (1..=30).map(|i| ExploreLineRange { start: i * 10, end: i * 10 + 4 }).collect::<Vec<_>>();
    let inside = intersect_range(ExploreLineRange { start: 14, end: 300 }, &served);
    assert_eq!(inside.len(), 30);
    assert_eq!(inside[0], ExploreLineRange { start: 14, end: 14 });
    assert_eq!(inside[29], ExploreLineRange { start: 300, end: 300 });
}
