//! `use_statements`: the `use` statements of blanked Rust text.

/// How long a `use` tree may be, in characters, before the statement is not read.
const MAX_TREE: usize = 2000;

/// The tree of a `use` whose keyword is at `kw`: `use`, whitespace, then 1 to `MAX_TREE` characters up to a `;`.
/// Returns where the tree starts and the `;`.
fn statement_at(text: &str, kw: usize) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    if !b.get(kw..)?.starts_with(b"use") {
        return None;
    }
    let mut start = kw + 3;
    while start < b.len() && b[start].is_ascii_whitespace() {
        start += 1;
    }
    if start == kw + 3 {
        return None;
    }
    let semi = start + text[start..].find(';')?;
    // An empty tree takes the whitespace's last character, as the pattern's backtracking would.
    if semi == start {
        return (start >= kw + 5).then_some((start - 1, semi));
    }
    (text[start..semi].chars().count() <= MAX_TREE).then_some((start, semi))
}

/// Every `use` statement of `text` (comments and strings blanked), as `(at, kw, tree)`: the matches of the fork's
/// `/(?:^|[;{}\s])use\s+([^;]{1,2000});/g`, where `at` is the match's start (the character before `use`, or 0), `kw`
/// the keyword's offset and `tree` what it binds. A `use` right after the `;` of the one before is no match: that `;`
/// was the earlier match's.
pub fn use_statements(text: &str) -> Vec<(usize, usize, &str)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut p = 0;
    while p < b.len() {
        let prefixed = matches!(b[p], b';' | b'{' | b'}') || b[p].is_ascii_whitespace();
        let found = (p == 0).then(|| statement_at(text, 0).map(|s| (0, s))).flatten().or_else(|| {
            prefixed.then(|| statement_at(text, p + 1).map(|s| (p + 1, s))).flatten()
        });
        match found {
            Some((kw, (start, semi))) => {
                out.push((p, kw, &text[start..semi]));
                p = semi + 1;
            }
            None => p += 1,
        }
    }
    out
}
