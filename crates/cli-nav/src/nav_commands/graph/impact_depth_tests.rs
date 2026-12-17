// codechi:test zut
use super::impact_depth;

#[test]
fn no_value_or_an_empty_one_is_the_default_two() {
    assert_eq!(impact_depth(None), 2.0);
    assert_eq!(impact_depth(Some("")), 2.0);
}

#[test]
fn parse_int_then_clamped_to_one_through_ten() {
    let huge = format!("1{}", "0".repeat(400));
    let negative_huge = format!("-{huge}");
    for (text, expected) in [
        ("1", 1.0),
        ("4", 4.0),
        ("10", 10.0),
        ("3.9", 3.0),
        ("7x", 7.0),
        ("0", 1.0),
        ("-0", 1.0),
        ("-3", 1.0),
        ("11", 10.0),
        ("99", 10.0),
        (huge.as_str(), 10.0),
        (negative_huge.as_str(), 1.0),
    ] {
        assert_eq!(impact_depth(Some(text)), expected, "{text}");
    }
}

#[test]
fn no_digits_stay_nan_through_the_clamp() {
    // Math.min(Math.max(NaN, 1), 10) is NaN: the walk then has no depth limit.
    for text in ["abc", "-", " ", "Infinity"] {
        assert!(impact_depth(Some(text)).is_nan(), "{text:?}");
    }
}
