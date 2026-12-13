//! `bind_matches`: record what a file's `match` arms bind.

use std::collections::HashMap;

use crate::bind_pattern::bind_pattern;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::walk_top;
use resolve_rust_tokens::word_at;
use resolve_rust_tokens::word_hits;

/// The arms of the `match` whose block opens at `open`: records each arm's pattern (without its guard, which sees
/// what it binds), visible from the guard through the arm's body.
fn bind_arms(s: &RustScopes, open: usize, scrutinee: &str, out: &mut HashMap<String, Vec<RustBinding>>) {
    let b = s.code.as_bytes();
    let end = s.close.get(&open).copied().unwrap_or(b.len());
    let mut arm_start = open + 1;
    let mut p = open + 1;
    while p < end {
        let c = b[p];
        if c == b'(' || c == b'[' || c == b'{' {
            p = s.close.get(&p).copied().unwrap_or(end) + 1;
            continue;
        }
        if c != b'=' || b.get(p + 1) != Some(&b'>') {
            p += 1;
            continue;
        }
        let guard = walk_top(b, arm_start, p, &s.close, false, &|i| b[i] == b'i' && word_at(b, i, "if"));
        let mut q = skip_space(b, p + 2);
        let arm_end;
        if b.get(q) == Some(&b'{') {
            arm_end = s.close.get(&q).copied().unwrap_or(end);
            q = skip_space(b, arm_end + 1);
            q = if b.get(q) == Some(&b',') { q + 1 } else { arm_end + 1 };
        } else {
            arm_end = walk_top(b, q, end, &s.close, false, &|i| b[i] == b',');
            q = arm_end + 1;
        }
        bind_pattern(s, (arm_start, guard), RustBindingKind::Arm, (guard, arm_end), Some(scrutinee), out);
        arm_start = q;
        p = q;
    }
}

/// Records what the arms of every `match scrutinee { … }` bind, with the scrutinee (the fork's `match` pass of
/// `readRustBindings`).
pub(crate) fn bind_matches(s: &RustScopes, out: &mut HashMap<String, Vec<RustBinding>>) {
    let b = s.code.as_bytes();
    let n = b.len();
    for at in word_hits(b, "match") {
        let from = at + 5;
        let open = walk_top(b, from, n, &s.close, false, &|i| matches!(b[i], b'{' | b';' | b'}'));
        if b.get(open) != Some(&b'{') {
            continue;
        }
        let scrutinee = s.code.get(from..open).unwrap_or_default().trim();
        if !scrutinee.is_empty() {
            bind_arms(s, open, scrutinee, out);
        }
    }
}
