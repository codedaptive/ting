// codechi:test zut
use super::is_space::is_space;

#[test]
fn space_is_the_four_ascii_blanks() {
    for c in [' ', '\t', '\n', '\r'] {
        assert!(is_space(c as u16));
    }
}

#[test]
fn other_blanks_are_not_space() {
    for c in [0x0B, 0x0C, 0xA0, 0xFEFF, 0] {
        assert!(!is_space(c));
    }
}
