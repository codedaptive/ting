//! `is_ident_char`: whether a character is part of an identifier for the whole-word tests (fork orphans.ts `IDENT`).

use regex::Regex;
use std::sync::LazyLock;

/// The non-ASCII half of the identifier class: Unicode letters and numbers by general category, as the fork's
/// `\p{L}\p{N}` reads them (`char::is_alphabetic` is a wider property, so it is not used).
static NON_ASCII_IDENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}]$").unwrap_or_else(|err| panic!("invalid identifier class: {err}")));

/// True when `c` is in `[\p{L}\p{N}_$]`: a letter, a number, `_` or `$`.
pub fn is_ident_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_' || c == '$';
    }
    let mut buf = [0u8; 4];
    NON_ASCII_IDENT.is_match(c.encode_utf8(&mut buf))
}
