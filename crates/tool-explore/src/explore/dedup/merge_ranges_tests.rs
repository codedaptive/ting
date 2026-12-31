// codechi:test zit
use super::*;
use crate::explore::session::*;
#[test]
fn merges_without_detail_cap() {
    let r = (0..30)
        .map(|i| ExploreLineRange {
            start: i * 10 + 1,
            end: i * 10 + 3,
        })
        .collect::<Vec<_>>();
    assert_eq!(merge_ranges(&r).len(), 30);
}
