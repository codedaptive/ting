//! `opens_closure`: does a `|` open a closure's parameter list?

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The identifier the text up to and including `k` ends in, looked for in its last nine bytes (the fork reads
/// `/([A-Za-z_]\w*)$/` over that window).
fn trailing_word(code: &[u8], k: usize) -> &[u8] {
    let window = k.saturating_sub(8);
    let mut start = k + 1;
    while start > window && is_word(code[start - 1]) {
        start -= 1;
    }
    while start <= k && !(code[start].is_ascii_alphabetic() || code[start] == b'_') {
        start += 1;
    }
    &code[start..=k]
}

/// Whether the `|` at `i` opens a closure's parameter list (the fork's `opensClosure`): it stands where an expression
/// starts (after `(`, `[`, `{`, `,`, `=`, `;`, a lone `:`, `=>`, or `move` / `return` / `async` / `static`), never after
/// an operand, where it is a bitwise or or a pattern's alternative.
pub fn opens_closure(code: &[u8], i: usize) -> bool {
    let Some(k) = (0..i).rev().find(|&k| !code[k].is_ascii_whitespace()) else {
        return true;
    };
    let prev = if k > 0 { code[k - 1] } else { 0 };
    match code[k] {
        b':' => prev != b':',
        b'(' | b'[' | b'{' | b',' | b'=' | b';' => true,
        b'>' => prev == b'=',
        c if is_word(c) => matches!(trailing_word(code, k), b"move" | b"return" | b"async" | b"static"),
        _ => false,
    }
}
