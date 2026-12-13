//! `name_index`: where a declared name stands in its head.

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// The byte offset of `name` in `head` as a whole word, past attributes and modifiers. A plain search: a declared
/// name can be an operator (Scala's `*`, `|+|`), which no pattern built from it could match safely.
pub(super) fn name_index(head: &str, name: &str) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(found) = head[from..].find(name) {
        let at = from + found;
        let before = head[..at].chars().next_back();
        let after = head[at + name.len()..].chars().next();
        if !is_word(before) && !is_word(after) {
            return Some(at);
        }
        from = at + head[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}
