// codechi:test zut
//! `is_diacritic`.

use super::is_diacritic::is_diacritic;

#[test]
fn the_masked_combining_marks_are_diacritics() {
    assert!(is_diacritic(0x0300));
    assert!(is_diacritic(0x0301));
    assert!(is_diacritic(0x0308));
}

#[test]
fn marks_outside_the_masks_and_the_range_are_not() {
    // Bit 5 of the first mask is clear: U+0305 COMBINING OVERLINE.
    assert!(!is_diacritic(0x0305));
    assert!(!is_diacritic(0x02FF));
    assert!(!is_diacritic(0x0332));
    assert!(!is_diacritic('e' as u32));
}
