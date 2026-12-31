// codechi:test zit
use super::{next_json_token, JsonToken};

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Every token of `text` with its start, up to the end; None at the first failure.
fn tokens(text: &str, jsonc: bool) -> Option<Vec<(JsonToken, usize)>> {
    let units = u(text);
    let mut out = Vec::new();
    let mut pos = 0;
    loop {
        let (token, start, end) = next_json_token(&units, pos, jsonc)?;
        if token == JsonToken::End {
            return Some(out);
        }
        out.push((token, start));
        pos = end;
    }
}

fn number(text: &str) -> JsonToken {
    JsonToken::Number(text.into())
}

#[test]
fn punctuation_keywords_and_numbers_with_their_offsets() {
    let got = tokens("{ \"a\" :[1,-2.5e+3, true,false ,null]}", false).unwrap();
    assert_eq!(
        got,
        [
            (JsonToken::OpenBrace, 0),
            (JsonToken::String(u("a")), 2),
            (JsonToken::Colon, 6),
            (JsonToken::OpenBracket, 7),
            (number("1"), 8),
            (JsonToken::Comma, 9),
            (number("-2.5e+3"), 10),
            (JsonToken::Comma, 17),
            (JsonToken::True, 19),
            (JsonToken::Comma, 23),
            (JsonToken::False, 24),
            (JsonToken::Comma, 30),
            (JsonToken::Null, 31),
            (JsonToken::CloseBracket, 35),
            (JsonToken::CloseBrace, 36),
        ]
    );
}

#[test]
fn comments_are_trivia_only_for_jsonc() {
    let text = "/* note */ 1 // tail";
    assert_eq!(tokens(text, true), Some(vec![(number("1"), 11)]));
    assert_eq!(tokens(text, false), None);
    // A line comment ends at a lone `\r` as at `\n`.
    assert_eq!(tokens("// a\r2", true), Some(vec![(number("2"), 5)]));
    assert_eq!(tokens("/**/3", true), Some(vec![(number("3"), 4)]));
}

#[test]
fn an_unclosed_comment_or_a_lone_slash_fails() {
    assert_eq!(tokens("/* saved by the editor {}", true), None);
    assert_eq!(tokens("/*/", true), None);
    assert_eq!(tokens("/ 1", true), None);
}

#[test]
fn only_space_tab_and_line_breaks_are_whitespace() {
    assert_eq!(tokens(" \t\r\n1", false), Some(vec![(number("1"), 4)]));
    for other in ["\u{feff}1", "\u{a0}1", "\u{b}1", "\u{c}1", "\u{2028}1", "\u{3000}1"] {
        assert_eq!(tokens(other, true), None, "{other:?}");
    }
}

#[test]
fn numbers_follow_the_json_grammar() {
    assert_eq!(tokens("0", false), Some(vec![(number("0"), 0)]));
    assert_eq!(tokens("-0.5E7", false), Some(vec![(number("-0.5E7"), 0)]));
    // A leading zero ends the number: `01` is two numbers, which the parser rejects.
    assert_eq!(tokens("01", false), Some(vec![(number("0"), 0), (number("1"), 1)]));
    for bad in ["-", "-x", "1.", "1.e3", "1e", "1e+", ".5", "+1"] {
        assert_eq!(tokens(bad, true), None, "{bad}");
    }
}

#[test]
fn unknown_words_and_single_quotes_fail() {
    for bad in ["True", "nul", "nullx", "undefined", "NaN", "Infinity", "'a'", "0x1F", "@", "1x"] {
        assert_eq!(tokens(bad, true), None, "{bad}");
    }
}

#[test]
fn offsets_are_utf16_units() {
    assert_eq!(tokens("\"\u{1F600}\" 1", false), Some(vec![(JsonToken::String(u("\u{1F600}")), 0), (number("1"), 5)]));
}
