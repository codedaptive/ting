// codechi:test zut
use super::comma_count;

#[test]
fn groups_digits_from_the_right() {
    for (count, expected) in [(0, "0"), (7, "7"), (999, "999"), (1000, "1,000"), (166980, "166,980"), (1234567, "1,234,567")] {
        assert_eq!(comma_count(count), expected, "{count}");
    }
}
