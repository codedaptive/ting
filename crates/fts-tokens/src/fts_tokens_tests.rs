// codechi:test zit
//! `fts_tokens`. The SQLite oracle for random text and the code-point sweep is crates/tessera/tests/validation/tools/search_fts5_oracle.rs.

use crate::fts_tokens;
use crate::FtsToken;

fn texts(text: &str) -> Vec<String> {
    fts_tokens(text).into_iter().map(|t| t.text).collect()
}

#[test]
fn keeps_camel_case_whole_and_folds_it() {
    assert_eq!(texts("getUserName"), ["getusername"]);
}

#[test]
fn splits_on_ascii_punctuation() {
    assert_eq!(
        texts("snake_case foo.bar a::b x/y a-b"),
        ["snake", "case", "foo", "bar", "a", "b", "x", "y", "a", "b"]
    );
    assert_eq!(texts("function:0123abcd"), ["function", "0123abcd"]);
}

#[test]
fn text_without_token_characters_has_no_tokens() {
    assert!(fts_tokens("").is_empty());
    assert!(fts_tokens("->").is_empty());
    assert!(fts_tokens(" - ").is_empty());
}

#[test]
fn reports_byte_spans() {
    assert_eq!(
        fts_tokens("Café x"),
        [
            FtsToken {
                text: "cafe".into(),
                start: 0,
                end: 5
            },
            FtsToken {
                text: "x".into(),
                start: 6,
                end: 7
            },
        ]
    );
}

#[test]
fn a_combining_diacritic_extends_a_token_but_never_starts_one() {
    assert_eq!(
        fts_tokens("e\u{301}x"),
        [FtsToken {
            text: "ex".into(),
            start: 0,
            end: 4
        }]
    );
    assert_eq!(
        fts_tokens("\u{301}a"),
        [FtsToken {
            text: "a".into(),
            start: 2,
            end: 3
        }]
    );
}

#[test]
fn non_ascii_letters_join_and_symbols_split() {
    assert_eq!(texts("日本語 Ünïcödé"), ["日本語", "unicode"]);
    assert_eq!(texts("a😀b"), ["a", "b"]);
    assert_eq!(texts("a\u{E000}b"), ["a\u{E000}b"]);
}
