// codechi:test zut
use super::format_number;

#[test]
fn groups_counts_in_threes() {
    for (n, expected) in [(0, "0"), (12, "12"), (1234, "1,234"), (1234567, "1,234,567")] {
        assert_eq!(format_number(n), expected);
    }
}
