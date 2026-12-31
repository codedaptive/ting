// codechi:test zut
//! `is_cpp_identifier`: the fork's `/^[A-Za-z_]\w*$/` with an ASCII `\w` (cpp-type-aliases.ts:130).

use super::is_cpp_identifier::is_cpp_identifier;

#[test]
fn zut_cpp_identifier_accepts_ascii_names() {
    for name in ["T", "_t", "sqlite3_tokenizer", "A1_b2"] {
        assert!(is_cpp_identifier(name), "{name}");
    }
}

#[test]
fn zut_cpp_identifier_refuses_other_spellings() {
    for name in ["", "1a", "$T", "T$", "ns::T", "a-b", "caf\u{e9}", "\u{e9}t"] {
        assert!(!is_cpp_identifier(name), "{name}");
    }
}
