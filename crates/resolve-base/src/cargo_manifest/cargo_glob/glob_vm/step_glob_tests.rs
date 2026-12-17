// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_lookbehind_capture_direction_matches_js() {
    // Oracle 4.0.7: the rightmost lookbehind capture is greedy first, leaving just a in capture 1.
    let glob = CargoGlob::new(r"abc(?<=([ab]+)([bc]+))\1").unwrap();
    assert!(glob.is_match("abca"));
    assert!(!glob.is_match("abcab"));
}
