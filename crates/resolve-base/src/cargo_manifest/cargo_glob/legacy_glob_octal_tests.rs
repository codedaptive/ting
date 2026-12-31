// codechi:test zut
use super::legacy_glob_octal;

#[test]
fn cargo_glob_legacy_octal_stops_at_255_or_a_non_octal_digit() {
    // Non-unicode JS RegExp oracle: \\400 is space + 0, \\118 is TAB + 8, and \\8 is identity escape 8.
    assert_eq!(legacy_glob_octal(&[52, 48, 48]), [32, 48]);
    assert_eq!(legacy_glob_octal(&[49, 49, 56]), [9, 56]);
    assert_eq!(legacy_glob_octal(&[56]), [56]);
    assert_eq!(legacy_glob_octal(&[51, 55, 55]), [255]);
}
