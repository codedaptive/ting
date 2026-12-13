//! `read_impls`: the `impl` and `trait` blocks in blanked Rust text.

use std::collections::HashMap;

use resolve_rust_tokens::angle_close;
use resolve_rust_tokens::ident_at;
use crate::rust_impl_block::RustImplBlock;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::word_at;
use resolve_rust_tokens::word_hits;

/// Whether the `impl` at `at` starts an item: after `{`, `}`, `;`, `]` (an attribute), `unsafe` or `default`, or the
/// file's start; not the `impl Trait` of a type, which follows a `:`, `(`, `,`, `<`, `&` or `->`.
fn starts_item(b: &[u8], at: usize) -> bool {
    let Some(k) = (0..at).rev().find(|&k| !b[k].is_ascii_whitespace()) else {
        return true;
    };
    if b"{};]".contains(&b[k]) {
        return true;
    }
    let tail = &b[k.saturating_sub(7)..=k];
    [&b"unsafe"[..], &b"default"[..]].iter().any(|w| {
        tail.ends_with(w) && {
            let start = k + 1 - w.len();
            start == k.saturating_sub(7) || !(b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_')
        }
    })
}

/// The `{` of the block after a header from `p`, and where its `where` clause's text starts; a `;` or `}` first is
/// no block.
fn open_after(b: &[u8], p: usize, close: &HashMap<usize, usize>) -> (Option<usize>, Option<usize>) {
    let n = b.len();
    let mut where_at = None;
    let mut q = p;
    while q < n {
        match b[q] {
            b'{' => return (Some(q), where_at),
            b';' | b'}' => break,
            b'(' | b'[' => {
                q = close.get(&q).copied().unwrap_or(n) + 1;
                continue;
            }
            b'w' if where_at.is_none() && word_at(b, q, "where") => where_at = Some(q + 5),
            _ => {}
        }
        q += 1;
    }
    (None, where_at)
}

/// Every `impl<…> … {` and `trait Name<…>: … {` block of `code`, in source order (the fork's impl pass of
/// `readRustScopes`).
pub fn read_impls(code: &str, close: &HashMap<usize, usize>) -> Vec<RustImplBlock> {
    let b = code.as_bytes();
    let n = b.len();
    let mut hits: Vec<(usize, bool)> = word_hits(b, "impl").into_iter().map(|at| (at, false)).collect();
    hits.extend(word_hits(b, "trait").into_iter().map(|at| (at, true)));
    hits.sort_unstable();
    let mut impls = Vec::new();
    for (at, is_trait) in hits {
        if !is_trait && !starts_item(b, at) {
            continue;
        }
        let mut p = skip_space(b, at + if is_trait { 5 } else { 4 });
        if is_trait {
            let Some(name) = ident_at(code, p) else {
                continue;
            };
            p = skip_space(b, p + name.len());
        }
        let mut generics = String::new();
        if b.get(p) == Some(&b'<') {
            let Some(end) = angle_close(b, p, n) else {
                continue;
            };
            generics = code.get(p + 1..end).unwrap_or_default().to_string();
            p = end + 1;
        }
        let (Some(open), where_at) = open_after(b, p, close) else {
            continue;
        };
        let where_clause = where_at.and_then(|w| code.get(w..open)).unwrap_or_default();
        impls.push(RustImplBlock {
            at,
            is_trait,
            generics,
            where_clause: where_clause.to_string(),
            from: open,
            to: close.get(&open).copied().unwrap_or(n),
        });
    }
    impls
}
