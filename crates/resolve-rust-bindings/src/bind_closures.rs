//! `bind_closures`: record the parameters of a file's functions and closures.

use std::collections::HashMap;

use crate::bind_param::bind_param;
use resolve_rust_tokens::expression_end;
use resolve_rust_tokens::opens_closure;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::split_top;

/// How far a closure's parameter list may run before the `|` is taken for no closure.
const PARAMS_REACH: usize = 2000;

/// The `|` closing the parameter list opened at `i`, if it closes before a `;` or a closing bracket.
fn params_close(b: &[u8], i: usize, close: &HashMap<usize, usize>) -> Option<usize> {
    let mut depth = 0i32;
    let mut j = i + 1;
    while j < b.len() && j < i + PARAMS_REACH {
        let prev = b[j - 1];
        match b[j] {
            b'(' | b'[' | b'{' => {
                j = *close.get(&j)?;
            }
            b'<' => depth += 1,
            b'>' if prev != b'-' && prev != b'=' => depth -= 1,
            b'|' if depth <= 0 => return Some(j),
            b';' | b')' | b']' | b'}' => return None,
            _ => {}
        }
        j += 1;
    }
    None
}

/// Where a closure's body that starts after its `|` at `end` ends: a `-> T { … }` or `{ … }` block, else the
/// expression.
fn body_end(b: &[u8], end: usize, close: &HashMap<usize, usize>) -> usize {
    let n = b.len();
    let at = skip_space(b, end + 1);
    if b[at..].starts_with(b"->") {
        return match (at..n).find(|&q| b[q] == b'{') {
            Some(brace) => close.get(&brace).copied().unwrap_or(n),
            None => n,
        };
    }
    if b.get(at) == Some(&b'{') {
        return close.get(&at).copied().unwrap_or(n);
    }
    expression_end(b, at, close)
}

/// Records every function's parameters (visible in its body) and every closure's (visible in the closure's body), the
/// fork's first two passes of `readRustBindings`. Closures nest: the body is read on.
pub(crate) fn bind_closures(s: &RustScopes, out: &mut HashMap<String, Vec<RustBinding>>) {
    let b = s.code.as_bytes();
    for f in &s.fns {
        for span in split_top(b, f.from + 1, f.params_end, &s.close, true) {
            bind_param(s, span, RustBindingKind::Param, (f.body, f.to), out);
        }
    }
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'|' {
            i += 1;
            continue;
        }
        // `||`: no parameters, or an or; `|=` an assignment.
        if b.get(i + 1) == Some(&b'|') {
            i += 2;
            continue;
        }
        let end = (b.get(i + 1) != Some(&b'=') && opens_closure(b, i))
            .then(|| params_close(b, i, &s.close))
            .flatten();
        let Some(end) = end else {
            i += 1;
            continue;
        };
        let scope = (end + 1, body_end(b, end, &s.close));
        for span in split_top(b, i + 1, end, &s.close, true) {
            bind_param(s, span, RustBindingKind::Closure, scope, out);
        }
        i = end + 1;
    }
}
