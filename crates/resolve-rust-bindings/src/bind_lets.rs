//! `bind_lets`: record what a file's `let`s bind.

use std::collections::HashMap;

use crate::bind_pattern::bind_pattern;
use resolve_rust_blocks::block_at;
use crate::is_binding_name::is_binding_name;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;
use resolve_rust_blocks::simple_binding;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::walk_top;
use resolve_rust_tokens::word_at;
use resolve_rust_tokens::word_hits;

/// Whether the `=` at `i` assigns: no `==`, `=>`, `!=`, `<=`, `>=`.
fn assigns(b: &[u8], i: usize) -> bool {
    let prev = if i > 0 { b[i - 1] } else { 0 };
    b[i] == b'=' && !matches!(b.get(i + 1), Some(b'=' | b'>')) && !b"=!<>".contains(&prev)
}

/// Whether the `let` at `at` is a condition's: `if let`, `while let`, `&& let`, read over the 16 bytes before it.
fn is_condition(b: &[u8], at: usize) -> bool {
    let window = &b[at.saturating_sub(16)..at];
    let text = window.trim_ascii_end();
    let word_end = |w: &[u8]| {
        text.ends_with(w) && {
            let start = text.len() - w.len();
            start == 0 || !(text[start - 1].is_ascii_alphanumeric() || text[start - 1] == b'_')
        }
    };
    text.ends_with(b"&&") || word_end(b"if") || word_end(b"while")
}

/// Records a condition's pattern: visible from the end of the value it matches to the end of the body's block.
fn bind_condition(s: &RustScopes, (pat_from, pat_end): (usize, usize), eq: usize, out: &mut HashMap<String, Vec<RustBinding>>) {
    let b = s.code.as_bytes();
    let n = b.len();
    let stop = |i: usize| b[i] == b'{' || b[i] == b';' || (b[i] == b'&' && b.get(i + 1) == Some(&b'&'));
    let value_end = walk_top(b, eq + 1, n, &s.close, false, &stop);
    let scrutinee = s.code.get(eq + 1..value_end).unwrap_or_default().trim();
    let open = if b.get(value_end) == Some(&b'{') {
        value_end
    } else {
        walk_top(b, value_end, n, &s.close, false, &|i| b[i] == b'{' || b[i] == b';')
    };
    if b.get(open) != Some(&b'{') {
        return;
    }
    let scope = (value_end, s.close.get(&open).copied().unwrap_or(n));
    bind_pattern(s, (pat_from, pat_end), RustBindingKind::Cond, scope, Some(scrutinee), out);
}

/// Where a `let` statement whose value starts after `eq` ends: its `;`, past a `let … else { … }`'s block; and where
/// its value ends.
fn statement_end(s: &RustScopes, eq: usize) -> (usize, usize) {
    let b = s.code.as_bytes();
    let n = b.len();
    let is_else = |i: usize| {
        b[i] == b'e' && word_at(b, i, "else") && !b[i.saturating_sub(64)..i].trim_ascii_end().ends_with(b"}")
    };
    let stop = walk_top(b, eq + 1, n, &s.close, false, &|i| b[i] == b';' || b[i] == b'}' || is_else(i));
    if b.get(stop) != Some(&b'e') {
        return (stop, stop);
    }
    let open = skip_space(b, stop + 4);
    let else_end = if b.get(open) == Some(&b'{') { s.close.get(&open).copied().unwrap_or(n) } else { n };
    let semi = skip_space(b, else_end + 1);
    (if b.get(semi) == Some(&b';') { semi } else { else_end }, stop)
}

/// Records what every `let` of the file binds (the fork's `let` pass of `readRustBindings`): a statement's names from
/// its end to the end of its block, a name alone with its written type or (with none) its value; a condition's from
/// the end of its value through its body.
pub(crate) fn bind_lets(s: &RustScopes, out: &mut HashMap<String, Vec<RustBinding>>) {
    let (code, b) = (s.code.as_str(), s.code.as_bytes());
    let n = b.len();
    for at in word_hits(b, "let") {
        let pat_from = at + 3;
        let pattern_stop = |i: usize| match b[i] {
            b';' | b'}' => true,
            b':' => b.get(i + 1) != Some(&b':') && b[i - 1] != b':',
            _ => assigns(b, i),
        };
        let pat_end = walk_top(b, pat_from, n, &s.close, false, &pattern_stop);
        if pat_end >= n {
            continue;
        }
        let mut ty = None;
        let mut eq = (b[pat_end] == b'=').then_some(pat_end);
        if b[pat_end] == b':' {
            let type_stop = |i: usize| b[i] == b';' || b[i] == b'}' || assigns(b, i);
            let type_end = walk_top(b, pat_end + 1, n, &s.close, true, &type_stop);
            if type_end >= n {
                continue;
            }
            ty = code.get(pat_end + 1..type_end).map(|t| t.trim().to_string());
            if b[type_end] == b'=' {
                eq = Some(type_end);
            }
        }
        if is_condition(b, at) {
            if let Some(eq) = eq {
                bind_condition(s, (pat_from, pat_end), eq, out);
            }
            continue;
        }
        let (stmt_end, init_end) = match eq {
            Some(eq) => statement_end(s, eq),
            None => (walk_top(b, pat_end, n, &s.close, false, &|i| b[i] == b';' || b[i] == b'}'), n),
        };
        let Some((_, block_end)) = block_at(&s.events, &s.open_after, &s.close, n, at) else {
            continue;
        };
        let scope = (stmt_end + 1, block_end);
        let init = eq.and_then(|eq| code.get(eq + 1..init_end)).map(|t| t.trim().to_string());
        let pattern = code.get(pat_from..pat_end).unwrap_or_default();
        let Some((name, offset)) = simple_binding(pattern, true) else {
            bind_pattern(s, (pat_from, pat_end), RustBindingKind::Let, scope, init.as_deref(), out);
            continue;
        };
        if is_binding_name(name) {
            out.entry(name.to_string()).or_default().push(RustBinding {
                at: pat_from + offset,
                kind: RustBindingKind::Let,
                from: scope.0,
                to: scope.1,
                init: if ty.is_none() { init } else { None },
                ty,
                site: None,
                scrutinee: None,
            });
        }
    }
}
