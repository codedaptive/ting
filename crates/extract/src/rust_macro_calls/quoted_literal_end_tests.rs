// codechi:test zut
//! Tests for `quoted_literal_end`.

use super::quoted_literal_end;

#[test]
fn ends_strings_after_their_closing_quote_past_escapes() {
    assert_eq!(quoted_literal_end(r#""a\"b" x"#, 0), Some(6));
    assert_eq!(quoted_literal_end(r#"b"\\" x"#, 0), Some(5));
    assert_eq!(quoted_literal_end("\"open", 0), Some(5));
}

#[test]
fn ends_raw_strings_at_a_quote_with_as_many_hashes() {
    assert_eq!(quoted_literal_end(r##"r#"a"#b"##, 0), Some(6));
    assert_eq!(quoted_literal_end(r###"r##"a"#b"## z"###, 0), Some(11));
    assert_eq!(quoted_literal_end(r#"br"x" y"#, 0), Some(5));
    assert_eq!(quoted_literal_end(r#"r"a\" z"#, 0), Some(5));
}

#[test]
fn ends_char_literals_including_escapes_and_multibyte_chars() {
    assert_eq!(quoted_literal_end("'x' y", 0), Some(3));
    assert_eq!(quoted_literal_end(r"'\'' y", 0), Some(4));
    assert_eq!(quoted_literal_end(r"'\u{1F600}' y", 0), Some(11));
    assert_eq!(quoted_literal_end("'é' y", 0), Some(4));
    assert_eq!(quoted_literal_end("b'x' y", 0), Some(4));
}

#[test]
fn finds_no_literal_at_names_lifetimes_and_raw_identifiers() {
    for source in [
        "'a>",
        "'outer: loop",
        "r#type",
        "bread",
        "r",
        "b + 1",
        "x\"y\"",
    ] {
        assert_eq!(quoted_literal_end(source, 0), None, "source: {source}");
    }
}
