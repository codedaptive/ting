// codechi:test zut
use super::files_per_batch_or_cold::files_per_batch_or_cold;

#[test]
fn zero_takes_the_cold_build_batch_and_an_explicit_size_is_kept() {
    for (asked, expected) in [(0, 200), (1, 1), (7, 7), (500, 500)] {
        assert_eq!(files_per_batch_or_cold(asked), expected, "{asked}");
    }
}
