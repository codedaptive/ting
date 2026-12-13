//! `is_rust_macro_brace`: does a `{` open a macro's input?

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whether the `{` at `at` opens a macro's input: `name! {`, `path::name! {`, `macro_rules! name {` (the fork's
/// `isRustMacroBrace`).
pub(crate) fn is_rust_macro_brace(text: &str, at: usize) -> bool {
    let b = text.as_bytes();
    let Some(p) = (0..at).rev().find(|&p| !b[p].is_ascii_whitespace()) else {
        return false;
    };
    if b[p] == b'!' {
        return true;
    }
    // `macro_rules! name {`: the name, then the `!` before it.
    let name_start = (0..=p).rev().take_while(|&q| is_word(b[q])).last();
    let Some(name_start) = name_start else {
        return false;
    };
    let Some(bang) = (0..name_start).rev().find(|&q| !b[q].is_ascii_whitespace()) else {
        return false;
    };
    if b[bang] != b'!' {
        return false;
    }
    let before = b[bang.saturating_sub(24)..bang].trim_ascii_end();
    before.ends_with(b"macro_rules") && {
        let start = before.len() - "macro_rules".len();
        start == 0 || !is_word(before[start - 1])
    }
}
