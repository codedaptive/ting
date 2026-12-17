// codechi:test zit
use super::super::CargoGlob;

#[test]
fn cargo_glob_lookahead_is_atomic_and_keeps_its_first_capture() {
    // Oracle 4.0.7: (?=(a+)) captures greedily; lookahead cannot backtrack to shorten the capture for the suffix.
    let atomic = CargoGlob::new(r"(?=(a+))a\1*").unwrap();
    assert!(!atomic.is_match("aaa"));
    assert!(!atomic.is_match("aab"));
    let capture = CargoGlob::new(r"(?=(a+))\1*").unwrap();
    assert!(capture.is_match("aaa"));
    assert!(!capture.is_match("b"));
}
