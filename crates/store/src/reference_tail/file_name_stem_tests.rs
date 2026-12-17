// codechi:test zut
//! The shared stem takes the first dot after the first character, never a path normalization.

use super::file_name_stem::file_name_stem;

#[test]
fn retry_keys_file_stem_keeps_leading_dots_and_multibyte_names() {
    for (name, expected) in [
        ("types.d.ts", "types"),
        (".eslintrc.js", ".eslintrc"),
        ("b.h", "b"),
        ("plain", "plain"),
        ("", ""),
        (".", "."),
        ("..", "."),
        ("é.rs", "é"),
        ("🦀.rs", "🦀"),
    ] {
        assert_eq!(file_name_stem(name), expected, "{name}");
    }
}
