use super::thousands;

#[test]
fn thousands_groups_from_the_right() {
    for (count, expected) in [(0, "0"), (999, "999"), (1000, "1,000"), (166980, "166,980"), (1234567, "1,234,567")] {
        assert_eq!(thousands(count), expected, "{count}");
    }
}
