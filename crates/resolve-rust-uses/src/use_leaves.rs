//! `use_leaves`: the items a `use` tree binds, by the names they are bound as.

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The end of the identifier run starting at `p`.
fn run_end(b: &[u8], p: usize) -> usize {
    let mut e = p + 1;
    while e < b.len() && is_word(b[e]) {
        e += 1;
    }
    e
}

/// The first non-whitespace offset at or after `p`.
fn skip_ws(b: &[u8], mut p: usize) -> usize {
    while p < b.len() && b[p].is_ascii_whitespace() {
        p += 1;
    }
    p
}

/// Whether the word `word` stands at `at`, with no word character after it.
fn word_at(b: &[u8], at: usize, word: &[u8]) -> bool {
    b[at..].starts_with(word) && b.get(at + word.len()).is_none_or(|&c| !is_word(c))
}

/// The leaves of `tree`: each identifier followed by `,`, `}`, the end or ` as`, and each `as` alias (the fork's
/// `/([A-Za-z_]\w*)\s*(?=[,}]|$|\s+as\b)|\bas\s+([A-Za-z_]\w*)/g`, the alias for the second).
fn leaves(tree: &str, out: &mut Vec<String>) {
    let b = tree.as_bytes();
    let mut p = 0;
    while p < b.len() {
        if !(b[p].is_ascii_alphabetic() || b[p] == b'_') {
            p += 1;
            continue;
        }
        let e = run_end(b, p);
        let f = skip_ws(b, e);
        if f == b.len() || b[f] == b',' || b[f] == b'}' || (f > e && word_at(b, f, b"as")) {
            out.push(tree[p..e].to_string());
            p = e;
            continue;
        }
        let bounded = p == 0 || !is_word(b[p - 1]);
        if &b[p..e] == b"as" && bounded && f > e && (b[f].is_ascii_alphabetic() || b[f] == b'_') {
            let g = run_end(b, f);
            out.push(tree[f..g].to_string());
            p = g;
            continue;
        }
        p = e;
    }
}

/// The modules a `use` tree binds through `m::{self, …}` (`use std::io::{self, Read}` binds `io`), as the fork's
/// `/([A-Za-z_]\w*)\s*::\s*\{[^{}]*\bself\b/g` finds them.
fn self_modules(tree: &str, out: &mut Vec<String>) {
    let b = tree.as_bytes();
    let mut p = 0;
    while p < b.len() {
        if !(b[p].is_ascii_alphabetic() || b[p] == b'_') {
            p += 1;
            continue;
        }
        let e = run_end(b, p);
        let q = skip_ws(b, e);
        let open = b[q..].starts_with(b"::").then(|| skip_ws(b, q + 2)).filter(|&o| b.get(o) == Some(&b'{'));
        let Some(open) = open else {
            p = e;
            continue;
        };
        let end = (open + 1..b.len()).find(|&i| b[i] == b'{' || b[i] == b'}').unwrap_or(b.len());
        let last_self = (open + 1..end).rev().find(|&i| !is_word(b[i - 1]) && i + 4 <= end && word_at(b, i, b"self"));
        match last_self {
            Some(at) => {
                out.push(tree[p..e].to_string());
                p = at + 4;
            }
            None => p = e,
        }
    }
}

/// The items a `use` tree binds, by the names they are bound as: its leaves (an `as` alias by its alias, the name it
/// renames too), and a module brought in through `m::{self, …}`; `self` and `as` themselves are no item.
pub(crate) fn use_leaves(tree: &str) -> Vec<String> {
    let mut out = Vec::new();
    leaves(tree, &mut out);
    out.retain(|id| id != "self" && id != "as");
    self_modules(tree, &mut out);
    out
}
