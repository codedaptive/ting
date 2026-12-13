use ::fts_tokens::{fts_tokens, FtsToken};

fn texts(text: &str) -> Vec<String> {
    fts_tokens(text).into_iter().map(|t| t.text).collect()
}

#[test]
fn identifiers_split_at_punctuation_but_keep_camel_case_and_digits_together() {
    assert_eq!(texts("getUserName_2.foo::bar/x-y"), ["getusername", "2", "foo", "bar", "x", "y"]);
    assert!(texts(" -> ").is_empty());
    assert!(texts("").is_empty());
}

#[test]
fn letters_numbers_private_use_and_unassigned_characters_join_tokens() {
    assert_eq!(texts("日本語Ⅻ😀a\u{E000}b\u{a0}c\u{10ffff}"), ["日本語ⅻ", "a\u{E000}b", "c\u{10ffff}"]);
    assert_eq!(texts("a\u{fffe}b\u{ffff}c\u{fffd}d"), ["a", "b", "c", "d"]);
}

#[test]
fn folding_removes_single_accents_but_keeps_letters_with_multiple_marks() {
    assert_eq!(texts("Ünïcödé ǖ ø ΣПＡẞ\u{10400}"), ["unicode", "ǖ", "ø", "σпａß\u{10428}"]);
}

#[test]
fn combining_accents_extend_only_an_existing_tokens_original_byte_span() {
    assert_eq!(fts_tokens("\u{301}Café\u{301}\u{305}x"), [
        FtsToken { text: "cafe".into(), start: 2, end: 9 },
        FtsToken { text: "x".into(), start: 11, end: 12 }
    ]);
    assert_eq!(texts("e\u{301}x"), ["ex"]);
}

#[test]
fn tokenization_defers_the_index_length_limit() {
    let word = "a".repeat(32769);
    assert_eq!(fts_tokens(&word), [FtsToken { text: word.clone(), start: 0, end: word.len() }]);
}
