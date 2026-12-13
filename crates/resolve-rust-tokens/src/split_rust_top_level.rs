//! `split_rust_top_level`: split written types outside their brackets.

/// Parts at top-level separators; arrows close no angle bracket (fork `splitRustTopLevel`).
pub fn split_rust_top_level(text: &str, sep: u8) -> Vec<&str> {
    let mut depth = 0;
    let mut start = 0;
    let mut parts = Vec::new();
    for (i, c) in text.bytes().enumerate() {
        let step = depth_step(text.as_bytes(), i);
        depth += step;
        if step == 0 && c == sep && depth == 0 {
            parts.push(text[start..i].trim());
            start = i + 1;
        }
    }
    parts.push(text[start..].trim());
    parts.into_iter().filter(|p| !p.is_empty()).collect()
}

/// How the byte at `i` moves the bracket depth: an opener in, a closer out, the `>` of `->` or `=>` neither.
fn depth_step(b: &[u8], i: usize) -> i32 {
    match b[i] {
        b'(' | b'[' | b'{' | b'<' => 1,
        b')' | b']' | b'}' => -1,
        b'>' if !matches!(b.get(i.wrapping_sub(1)), Some(b'-' | b'=')) => -1,
        _ => 0,
    }
}
