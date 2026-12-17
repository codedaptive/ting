// codechi:test zut
use super::is_scan_blank;

#[test]
fn takes_line_blanks_only() {
    for c in [b' ', b'\t', b'\r', 0x0B, 0x0C] {
        assert!(is_scan_blank(c));
    }
    for c in [b'\n', b'a', 0xA0, 0xFF] {
        assert!(!is_scan_blank(c));
    }
}
