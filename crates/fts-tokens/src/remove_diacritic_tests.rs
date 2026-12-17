// codechi:test zut
//! `remove_diacritic`.

use super::remove_diacritic::remove_diacritic;

#[test]
fn an_accented_letter_becomes_its_base_letter() {
    assert_eq!(remove_diacritic('é' as u32), 'e' as u32);
    assert_eq!(remove_diacritic('ñ' as u32), 'n' as u32);
}

#[test]
fn a_combining_diacritic_becomes_nothing() {
    assert_eq!(remove_diacritic(0x0301), 0);
}

#[test]
fn letters_without_a_listed_base_stay() {
    assert_eq!(remove_diacritic('a' as u32), 'a' as u32);
    assert_eq!(remove_diacritic('ø' as u32), 'ø' as u32);
    // Two diacritics: only `remove_diacritics 2` strips them.
    assert_eq!(remove_diacritic('ǖ' as u32), 'ǖ' as u32);
}
