//! `stem_variants`: the fork's `getStemVariants` (query-utils.ts).

use search_scoring::stem_variants;

fn stems(term: &str) -> Vec<String> {
    stem_variants(term)
}

#[test]
fn strips_ing_with_e_and_undoubled_forms() {
    assert_eq!(stems("caching"), vec!["cach", "cache"]);
    assert_eq!(stems("running"), vec!["runn", "runne", "run"]);
    assert_eq!(stems("Handling"), vec!["handl", "handle"]);
    // Too short for -ing.
    assert!(stems("thing").is_empty());
}

#[test]
fn strips_tion_sion_and_ment() {
    assert_eq!(stems("eviction"), vec!["evict"]);
    assert_eq!(stems("expression"), vec!["express"]);
    assert_eq!(stems("management"), vec!["manage"]);
}

#[test]
fn folds_plurals_once_by_the_first_matching_ending() {
    assert_eq!(stems("entries"), vec!["entry"]);
    assert_eq!(stems("processes"), vec!["process"]);
    assert_eq!(stems("errors"), vec!["error"]);
    assert!(stems("class").is_empty());
}

#[test]
fn strips_ed_and_er() {
    assert_eq!(stems("handled"), vec!["handle", "handl"]);
    assert_eq!(stems("carried"), vec!["carrie", "carri", "carry"]);
    assert_eq!(stems("builder"), vec!["build", "builde"]);
    assert_eq!(stems("getter"), vec!["gett", "gette", "get"]);
    // -eed is not an -ed past tense.
    assert!(stems("speed").is_empty());
}

#[test]
fn compares_the_doubled_letter_as_utf16_code_units() {
    // The fork compares the last two code units: for an astral character those are its two surrogate halves,
    // never equal, so a doubled astral character is not undoubled.
    assert_eq!(stems("a😀😀ing"), vec!["a😀😀", "a😀😀e"]);
    // A doubled BMP letter is undoubled, accented or not.
    assert_eq!(stems("abééing"), vec!["abéé", "abéée", "abé"]);
}
