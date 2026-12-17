// codechi:test zut
//! Fork `dart-libraries.ts:113-150`: `readString`.

use super::read_dart_string::read_dart_string;

#[test]
fn dart_reads_a_single_quoted_string() {
    assert_eq!(read_dart_string("'a.dart';", 0), Some(("a.dart".to_owned(), 8)));
}

#[test]
fn dart_reads_a_triple_quoted_string_across_lines() {
    assert_eq!(read_dart_string("\"\"\"a\nb\"\"\"", 0), Some(("a\nb".to_owned(), 9)));
}

#[test]
fn dart_a_raw_string_keeps_its_backslash() {
    assert_eq!(read_dart_string(r"r'a\b'", 0), Some((r"a\b".to_owned(), 6)));
}

#[test]
fn dart_an_escape_keeps_the_next_character() {
    assert_eq!(read_dart_string(r"'a\'b'", 0), Some(("a'b".to_owned(), 6)));
}

#[test]
fn dart_an_interpolation_adds_nothing() {
    assert_eq!(read_dart_string("'a${x}b'", 0), Some(("ab".to_owned(), 8)));
}

#[test]
fn dart_a_single_quoted_string_ends_at_a_newline_with_nothing() {
    assert_eq!(read_dart_string("'a\nb'", 0), None);
}

#[test]
fn dart_no_quote_is_no_string() {
    assert_eq!(read_dart_string("as", 0), None);
}
