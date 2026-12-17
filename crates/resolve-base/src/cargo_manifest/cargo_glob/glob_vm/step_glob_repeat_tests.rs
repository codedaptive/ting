// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_repetition_resets_captures_and_backtracks_with_capture_state() {
    // Oracle 4.0.7: capture 2 is undefined after the final a iteration, so its backreference matches empty.
    for (pattern, yes, no) in [
        (r"(a|(b))+\2c*", "bac", "babc"),
        (r"(a|b)+\1*", "abb", "aba"),
        (r"(a)+\1*", "aaa", "a"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
}
