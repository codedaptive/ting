// codechi:test zit
use super::*;
#[test]
fn merges_adjacent_and_rejects_invalid_spans() {
    let (r, t) = coalesce_ranges(
        &[
            ExploreLineRange { start: 0, end: 4 },
            ExploreLineRange { start: 2, end: 3 },
            ExploreLineRange { start: 4, end: 9 },
            ExploreLineRange { start: 10, end: 2 },
        ],
        24,
    );
    assert_eq!(r, vec![ExploreLineRange { start: 2, end: 9 }]);
    assert!(!t);
    assert!(coalesce_ranges(&r, 0).0.is_empty());
}
