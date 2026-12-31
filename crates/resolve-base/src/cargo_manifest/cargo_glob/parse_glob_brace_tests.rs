// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_brace_ranges_are_sorted_character_ranges() {
    // Oracle expandRange sorts its arguments, so {c..a} is [a-c].
    assert!(CargoGlob::new("crates/{c..a}*")
        .unwrap()
        .is_match("crates/beta"));
    assert!(!CargoGlob::new("crates/{c..a}*")
        .unwrap()
        .is_match("crates/gamma"));
}
