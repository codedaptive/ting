//! `is_binding_name`: can a pattern's word bind a local?

/// Words a pattern writes that bind nothing.
const PATTERN_WORDS: [&str; 10] = [
    "ref", "mut", "box", "true", "false", "self", "Self", "crate", "super", "_",
];

/// Whether `id` binds a local where a pattern writes it (the fork's `isBindingName`): lower case or `_` first (an
/// upper-case word is a type, a variant or a constant), and no pattern keyword.
pub(crate) fn is_binding_name(id: &str) -> bool {
    let b = id.as_bytes();
    !b.is_empty()
        && (b[0].is_ascii_lowercase() || b[0] == b'_')
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        && !PATTERN_WORDS.contains(&id)
}
