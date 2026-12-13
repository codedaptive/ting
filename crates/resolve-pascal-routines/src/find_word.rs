//! `find_word`: where a name stands as a whole word in a text, whatever its case.

/// The byte offset of the first place at or after `from` where `lower` stands in `text` as a whole word, ASCII case
/// ignored: the fork's `new RegExp(`\\b${name}\\b`, 'i')` (pascal-scope.ts:226, 1098) without compiling a pattern
/// per name. A word character is an ASCII letter, digit or `_`, as JavaScript's `\w` is. `None` for an empty name.
pub fn find_word(text: &str, lower: &str, from: usize) -> Option<usize> {
    let hay = text.as_bytes();
    let needle = lower.as_bytes();
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    (from..=hay.len() - needle.len()).find(|&at| {
        hay[at..at + needle.len()].eq_ignore_ascii_case(needle)
            && (at == 0 || !is_word_byte(hay[at - 1]))
            && hay.get(at + needle.len()).is_none_or(|&b| !is_word_byte(b))
    })
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
