// codechi:test zut
use super::lineage_within_ceiling;

#[test]
fn lineage_within_ceiling_serves_eight_levels_and_refuses_nine() {
    let rows: [(usize, bool); 4] = [(1, true), (2, true), (8, true), (9, false)];
    for (levels, expected) in rows {
        assert_eq!(lineage_within_ceiling(levels), expected, "levels = {levels}");
    }
}
