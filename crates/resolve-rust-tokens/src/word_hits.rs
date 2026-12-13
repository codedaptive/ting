//! `word_hits`: every offset a word stands at, as a `\bword\b` search finds them.

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The offsets at which `word` (ASCII word characters) occurs in `code` with no ASCII word character on either side,
/// in order: the matches of the fork's `/\bword\b/g`, whose `\b` sees a non-ASCII character as no word character.
pub fn word_hits(code: &[u8], word: &str) -> Vec<usize> {
    let w = word.as_bytes();
    let mut out = Vec::new();
    if w.is_empty() || code.len() < w.len() {
        return out;
    }
    let mut i = 0;
    while i + w.len() <= code.len() {
        let hit = &code[i..i + w.len()] == w
            && (i == 0 || !is_word(code[i - 1]))
            && code.get(i + w.len()).is_none_or(|&c| !is_word(c));
        if hit {
            out.push(i);
            i += w.len();
        } else {
            i += 1;
        }
    }
    out
}
