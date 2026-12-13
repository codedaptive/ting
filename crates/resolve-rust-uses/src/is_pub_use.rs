//! `is_pub_use`: is a `use` a `pub use` of any reach?

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whether the `use` keyword at `kw` is a `pub use`, `pub(crate) use`, `pub(in path) use`, read over the 48 bytes
/// before it (the fork's `/\bpub(?:\s*\([^()]*\))?\s*$/`).
pub fn is_pub_use(text: &str, kw: usize) -> bool {
    let b = text.as_bytes();
    let window = &b[kw.saturating_sub(48)..kw];
    let mut w = window.trim_ascii_end();
    if w.ends_with(b")") {
        let Some(open) = w.iter().rposition(|&c| c == b'(') else {
            return false;
        };
        if w[open + 1..w.len() - 1].contains(&b')') {
            return false;
        }
        w = w[..open].trim_ascii_end();
    }
    w.ends_with(b"pub") && (w.len() == 3 || !is_word(w[w.len() - 4]))
}
