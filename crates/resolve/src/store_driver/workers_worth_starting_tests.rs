// codechi:test zut
use super::workers_worth_starting::workers_worth_starting;

#[test]
fn worth_is_ceiling_of_projected_seconds_over_two() {
    for (ms, expected) in [(0, 0), (1, 1), (1_999, 1), (2_000, 1), (2_001, 2), (4_000, 2), (4_001, 3), (8_000, 4)] {
        assert_eq!(workers_worth_starting(ms), expected, "{ms} ms");
    }
}
