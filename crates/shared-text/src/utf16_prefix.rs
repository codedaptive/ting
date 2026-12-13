//! `utf16_prefix`: the start of a string, measured as JavaScript measures it.

/// The longest prefix of `text` holding at most `units` UTF-16 code units: JavaScript's `text.slice(0, units)`. Where
/// the limit would split a surrogate pair, the pair is left out (a Rust string cannot hold half of one).
pub fn utf16_prefix(text: &str, units: usize) -> &str {
    let mut used = 0;
    for (at, ch) in text.char_indices() {
        used += ch.len_utf16();
        if used > units {
            return &text[..at];
        }
    }
    text
}
