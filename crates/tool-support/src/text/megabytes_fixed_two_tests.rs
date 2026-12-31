// codechi:test zut
use super::megabytes_fixed_two::megabytes_fixed_two;

#[test]
fn rounds_to_two_places_with_ties_up_as_to_fixed() {
    assert_eq!(megabytes_fixed_two(0), "0.00");
    assert_eq!(megabytes_fixed_two(1024 * 1024), "1.00");
    // 0.125 MiB and 0.375 MiB are exact ties: toFixed(2) gives "0.13" and "0.38".
    assert_eq!(megabytes_fixed_two(131_072), "0.13");
    assert_eq!(megabytes_fixed_two(393_216), "0.38");
    assert_eq!(megabytes_fixed_two(5_242_879), "5.00");
    assert_eq!(megabytes_fixed_two(123_456_789), "117.74");
}
