// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_unknown_posix_names_remain_raw_regex_class_characters() {
    // Oracle 4.0.7: [[:bogus:]]* emits [[:bogus:]\]..., and its negation does not insert a slash exclusion.
    for (pattern, yes, no) in [("[[:bogus:]]*", "b]", "b"), ("[^[:bogus:]]*", "/]", "b]")] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes));
        assert!(!glob.is_match(no));
    }
}
