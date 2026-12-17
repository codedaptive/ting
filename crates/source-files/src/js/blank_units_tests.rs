// codechi:test zut
use super::blank_units;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn blanks_every_unit_but_the_kept_ones() {
    let mut text = units("ab\r\ncd");
    blank_units(&mut text, 0, 6, b"\r\n");
    assert_eq!(String::from_utf16_lossy(&text), "  \r\n  ");
    let mut text = units("ab\r\ncd");
    blank_units(&mut text, 1, 5, b"\n");
    assert_eq!(String::from_utf16_lossy(&text), "a  \n d");
}

#[test]
fn a_non_ascii_unit_is_one_space_per_unit_and_the_end_is_clamped() {
    // 'é' is one unit, '🌿' two: JavaScript's replace blanks each unit.
    let mut text = units("é🌿x");
    blank_units(&mut text, 0, 99, b"");
    assert_eq!(String::from_utf16_lossy(&text), "    ");
}
