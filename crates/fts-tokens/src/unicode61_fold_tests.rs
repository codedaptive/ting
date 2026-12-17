// codechi:test zut
//! `unicode61_fold`.

use super::unicode61_fold::unicode61_fold;

fn fold(c: char) -> u32 {
    unicode61_fold(c as u32)
}

#[test]
fn folds_upper_case_to_lower_case() {
    assert_eq!(fold('A'), 'a' as u32);
    assert_eq!(fold('Σ'), 'σ' as u32);
    assert_eq!(fold('П'), 'п' as u32);
    assert_eq!(fold('Ａ'), 'ａ' as u32);
    assert_eq!(fold('ẞ'), 'ß' as u32);
    assert_eq!(unicode61_fold(0x10400), 0x10428); // Deseret
}

#[test]
fn folds_and_strips_diacritics_together() {
    assert_eq!(fold('Ä'), 'a' as u32);
    assert_eq!(fold('é'), 'e' as u32);
    assert_eq!(unicode61_fold(0x0301), 0);
}

#[test]
fn leaves_other_code_points_alone() {
    assert_eq!(fold('a'), 'a' as u32);
    assert_eq!(fold('ß'), 'ß' as u32);
    assert_eq!(fold('-'), '-' as u32);
    assert_eq!(fold('😀'), '😀' as u32);
}
