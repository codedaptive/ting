//! The prose and identifier vocabularies meet on normalized keys.
use search_segments::*;

#[test]
fn unicode_decomposition_drops_marks_and_preserves_other_letters() {
    for (word, expected) in [
        ("Übersicht", "ubersicht"),
        ("e\u{301}te\u{301}", "ete"),
        ("한", "\u{1112}\u{1161}\u{11AB}"),
        ("Straße", "straße"),
    ] {
        assert_eq!(normalize_prose_word(word), expected);
    }
}

#[test]
fn runs_of_letters_are_normalized_before_lookup() {
    assert_eq!(
        extract_prose_candidates("l'architecture des références"),
        ["architecture", "references"]
    );
}

#[test]
fn plural_lookup_retains_the_original_and_all_viable_singular_keys() {
    assert_eq!(segment_lookup_variants("services"), ["services", "service"]);
    assert_eq!(segment_lookup_variants("classes"), ["classes", "class"]);
    assert_eq!(
        segment_lookup_variants("caches"),
        ["caches", "cach", "cache"]
    );
    assert_eq!(segment_lookup_variants("class"), ["class"]);
    assert_eq!(segment_lookup_variants("boxes"), ["boxes"]);
}
