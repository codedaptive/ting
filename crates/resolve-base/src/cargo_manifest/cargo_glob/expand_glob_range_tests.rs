// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_multi_unit_ranges_follow_regex_classes_and_invalid_range_fallback() {
    // Oracle 4.0.7 makeRe({dot:false}): [10-12], [ab-cd], [2-a-z], and az..by (two regex dots).
    for (pattern, yes, no) in [
        ("{10..12}*", "10", "alpha"),
        ("{ab..cd}*", "b", "e"),
        ("{a..z..2}*", "5", "!"),
        ("{az..by}*", "az12by", "azby"),
        ("{az..by}*", "az..by", "az\n.by"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
}
