//! `ident_at`: the identifier starting at an offset.

/// The identifier (`[A-Za-z_][A-Za-z0-9_]*`) starting at byte `at` of `code`, if one does (the fork's `identAt`).
pub fn ident_at(code: &str, at: usize) -> Option<&str> {
    let b = code.as_bytes();
    let first = *b.get(at)?;
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return None;
    }
    let mut end = at + 1;
    while end < b.len() && (b[end].is_ascii_alphanumeric() || b[end] == b'_') {
        end += 1;
    }
    code.get(at..end)
}
