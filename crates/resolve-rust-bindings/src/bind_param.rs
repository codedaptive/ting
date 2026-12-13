//! `bind_param`: record what a function's or a closure's parameter binds.

use std::collections::HashMap;

use crate::bind_pattern::bind_pattern;
use crate::is_binding_name::is_binding_name;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;
use resolve_rust_blocks::simple_binding;
use resolve_rust_tokens::top_colon;

/// Records the parameter `pattern: Type` (a closure's may have no type) between `from` and `to`, visible over `scope`
/// (the fork's `param`): a name alone keeps the type written for it; any other pattern binds what it binds.
pub(crate) fn bind_param(
    s: &RustScopes,
    (from, to): (usize, usize),
    kind: RustBindingKind,
    scope: (usize, usize),
    out: &mut HashMap<String, Vec<RustBinding>>,
) {
    let colon = top_colon(s.code.as_bytes(), from, to, &s.close);
    let pattern_end = colon.unwrap_or(to);
    let pattern = s.code.get(from..pattern_end).unwrap_or_default();
    let Some((name, at)) = simple_binding(pattern, false) else {
        bind_pattern(s, (from, pattern_end), kind, scope, None, out);
        return;
    };
    if !is_binding_name(name) {
        return;
    }
    let ty = colon.and_then(|c| s.code.get(c + 1..to)).map(|t| t.trim().to_string());
    out.entry(name.to_string()).or_default().push(RustBinding {
        at: from + at,
        kind,
        from: scope.0,
        to: scope.1,
        ty,
        init: None,
        site: None,
        scrutinee: None,
    });
}
