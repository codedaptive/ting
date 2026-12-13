//! `contains_word`: the whole-word test of the added rule's pre-image check (fork orphans.ts `containsWord`).

use super::is_ident_char::is_ident_char;

/// True when `name` occurs in `text` with no identifier character (`[\p{L}\p{N}_$]`) on either side. Every start
/// position is tried, so an operator name (`==`) or a `$` name is tested the same way as a word. An empty name is
/// never contained.
pub fn contains_word(text: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(at) = text[from..].find(name) {
        let start = from + at;
        let before = text[..start].chars().next_back();
        let after = text[start + name.len()..].chars().next();
        if !before.is_some_and(is_ident_char) && !after.is_some_and(is_ident_char) {
            return true;
        }
        from = start + text[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}
