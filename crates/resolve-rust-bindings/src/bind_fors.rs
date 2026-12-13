//! `bind_fors`: record what a file's `for` loops bind.

use std::collections::HashMap;

use crate::bind_pattern::bind_pattern;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::walk_top;
use resolve_rust_tokens::word_at;
use resolve_rust_tokens::word_hits;

/// Records what every `for pattern in iterable { … }` binds, visible in the loop's body, with what it iterates as the
/// scrutinee (the fork's `for` pass of `readRustBindings`). `for<'a>` binds lifetimes and `impl Trait for Type {` no
/// names: neither has an `in` before its brace.
pub(crate) fn bind_fors(s: &RustScopes, out: &mut HashMap<String, Vec<RustBinding>>) {
    let b = s.code.as_bytes();
    let n = b.len();
    for at in word_hits(b, "for") {
        let p = skip_space(b, at + 3);
        if b.get(p) == Some(&b'<') {
            continue;
        }
        let in_stop = |i: usize| matches!(b[i], b'{' | b';' | b'=') || (b[i] == b'i' && word_at(b, i, "in"));
        let in_at = walk_top(b, p, n, &s.close, false, &in_stop);
        if b.get(in_at) != Some(&b'i') {
            continue;
        }
        let open = walk_top(b, in_at + 2, n, &s.close, false, &|i| b[i] == b'{' || b[i] == b';');
        if b.get(open) != Some(&b'{') {
            continue;
        }
        let iterated = s.code.get(in_at + 2..open).unwrap_or_default().trim();
        let scope = (open, s.close.get(&open).copied().unwrap_or(n));
        bind_pattern(s, (p, in_at), RustBindingKind::For, scope, Some(iterated), out);
    }
}
