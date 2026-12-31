// codechi:test zut
//! `normalize_prose_word`.

use crate::search::segments::normalize_prose_word;

#[test]
fn lowercases_and_strips_diacritics() {
    assert_eq!(normalize_prose_word("Übersicht"), "ubersicht");
    assert_eq!(normalize_prose_word("résolution"), "resolution");
    assert_eq!(normalize_prose_word("ÇA"), "ca");
    assert_eq!(normalize_prose_word("Ελληνικά"), "ελληνικα");
    assert_eq!(normalize_prose_word("Tiếng"), "tieng");
}

#[test]
fn drops_combining_marks_already_decomposed() {
    assert_eq!(normalize_prose_word("e\u{301}te\u{301}"), "ete");
}

#[test]
fn decomposes_hangul_syllables_as_nfd_does() {
    // NFD splits a Hangul syllable into its jamo; none is a mark, so all stay.
    assert_eq!(normalize_prose_word("한"), "\u{1112}\u{1161}\u{11AB}");
}

#[test]
fn keeps_letters_without_a_decomposition() {
    assert_eq!(normalize_prose_word("straße"), "straße");
    assert_eq!(normalize_prose_word("øre"), "øre");
    assert_eq!(normalize_prose_word("修复"), "修复");
}
