// codechi:test zut
use super::rust_byte_column::rust_byte_column;

#[test]
fn ascii_cyrillic_and_surrogate_pairs_map_to_utf8_boundaries() {
    for (text, column, byte) in [("abc", 2, 2), ("Яx", 1, 2), ("🦀x", 2, 4), ("🦀Яx", 3, 6)] {
        assert_eq!(rust_byte_column(text, column), byte);
    }
}

#[test]
fn invalid_columns_do_not_split_a_scalar_or_run_past_the_line() {
    assert_eq!(rust_byte_column("🦀Я", 1), 0);
    assert_eq!(rust_byte_column("🦀Я", 99), 6);
    assert_eq!(rust_byte_column("", 0), 0);
}

#[test]
fn ascii_line_ends_and_non_ascii_after_an_ascii_prefix() {
    for (text, column, byte) in [("abc", 3, 3), ("abc", 9, 3), ("a\u{e9} b", 3, 4), ("ab\u{1F980}c", 3, 2)] {
        assert_eq!(rust_byte_column(text, column), byte, "{text:?} at {column}");
    }
}
