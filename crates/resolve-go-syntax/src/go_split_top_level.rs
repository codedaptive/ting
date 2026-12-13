//! `go_split_top_level`: Go text split at separators outside brackets.

/// `s` split at each byte of `seps` that sits outside `(…)`, `[…]` and `{…}` (fork `goSplitTopLevel`,
/// `src/resolution/name-matcher.ts:27809-27825`). Always at least one part; the separators are dropped.
pub fn go_split_top_level<'s>(s: &'s str, seps: &str) -> Vec<&'s str> {
    let mut parts = Vec::new();
    let mut depth = 0i64;
    let mut from = 0;
    for (i, &c) in s.as_bytes().iter().enumerate() {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ if depth == 0 && seps.as_bytes().contains(&c) => {
                parts.push(&s[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&s[from..]);
    parts
}
