// codechi:test rit
use super::open_tier_index::open_tier_index;
use super::tier_matches_tests::kit_tier;
use super::tier_terms_with_prefix::tier_terms_with_prefix;
use ::shared::test_support::TempDir;

#[test]
fn the_range_holds_every_term_with_the_byte_prefix_in_order_and_no_other() {
    let dir = TempDir::new("tier-terms-with-prefix");
    let path = dir.join("t.db");
    let terms: Vec<String> = [
        "ab",
        "abc",
        "ab\u{FFFF}",
        "ab\u{10FFFD}z",
        "abd",
        "ac",
        "a",
        "\u{e9}a",
        "\u{e9}b",
        "e",
    ]
    .iter()
    .map(|t| t.to_string())
    .collect();
    kit_tier(&path, &[("n1".to_string(), terms)]);
    let tier = open_tier_index(&path).unwrap().unwrap();
    assert_eq!(
        tier_terms_with_prefix(&tier, "ab"),
        ["ab", "abc", "abd", "ab\u{FFFF}", "ab\u{10FFFD}z"]
    );
    assert_eq!(tier_terms_with_prefix(&tier, "abc"), ["abc"]);
    assert_eq!(tier_terms_with_prefix(&tier, "\u{e9}"), ["\u{e9}a", "\u{e9}b"]);
    assert!(tier_terms_with_prefix(&tier, "b").is_empty());
    assert!(tier_terms_with_prefix(&tier, "abcd").is_empty());
}
