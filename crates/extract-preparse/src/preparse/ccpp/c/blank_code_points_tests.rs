// codechi:test zut
use super::blank_code_points;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn indexes_code_points_not_units() {
    assert_eq!(String::from_utf16_lossy(&blank_code_points(&units("abc"), &[1])), "a c");
    // Index 2 is the `c` after the pair, and the pair stays.
    assert_eq!(String::from_utf16_lossy(&blank_code_points(&units("a🌿c"), &[2])), "a🌿 ");
    // A blank on the pair makes one space, so the text shortens by a unit.
    assert_eq!(blank_code_points(&units("a🌿c"), &[1]).len(), 3);
    assert_eq!(blank_code_points(&units("ab"), &[9]), units("ab"));
}
