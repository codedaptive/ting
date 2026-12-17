// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_positive_negative_lookbehind_and_named_references_match_the_oracle() {
    // Oracle: picomatch 4.0.7 makeRe(p,{dot:false}).source retains the lookbehind and named reference.
    for (pattern, yes, no) in [
        (r"a(?<=a)b*", "ab", "ac"),
        (r"a(?<!b)b*", "ab", "bb"),
        (r"ab(?<=a(b))\1*", "abb", "aba"),
        (r"(?<n>a)\k<n>*", "aa", "ab"),
        (r"(?<n>a)?\k<n>b*", "aab", "ab"),
        (r"\k<n>*", "k<n>", "n"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
    assert!(!CargoGlob::new(r"(?<n>a)\k<absent>*")
        .unwrap()
        .is_match("aa"));
    assert!(!CargoGlob::new("(?<1>a)*").unwrap().is_match("a"));
}
