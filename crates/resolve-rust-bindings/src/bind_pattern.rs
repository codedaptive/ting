//! `bind_pattern`: record the names a pattern binds.

use std::collections::HashMap;

use crate::is_binding_name::is_binding_name;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustPatternSite;
use resolve_rust_blocks::RustScopes;
use resolve_rust_blocks::simple_binding;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::split_top;
use crate::walk_pattern::walk_pattern;

/// Records each name the pattern between `from` and `to` binds, visible over `scope` (`from`, `to`), with what it is
/// matched against (the fork's `bindPattern`). A tuple pattern alone (`(k, v)`, `(i, mut x)`) binds a name at its top
/// as the tuple's field at its place: a site with no path.
pub(crate) fn bind_pattern(
    s: &RustScopes,
    (from, to): (usize, usize),
    kind: RustBindingKind,
    scope: (usize, usize),
    scrutinee: Option<&str>,
    out: &mut HashMap<String, Vec<RustBinding>>,
) {
    let (code, close) = (s.code.as_str(), &s.close);
    let b = code.as_bytes();
    let mut emit = |name: &str, at: usize, site: Option<RustPatternSite>| {
        out.entry(name.to_string()).or_default().push(RustBinding {
            at,
            kind,
            from: scope.0,
            to: scope.1,
            ty: None,
            init: None,
            site,
            scrutinee: scrutinee.map(String::from),
        });
    };
    let open = skip_space(b, from);
    let end = (b.get(open) == Some(&b'(')).then(|| close.get(&open).copied()).flatten();
    match end {
        Some(end) if end < to && skip_space(b, end + 1) >= to => {
            for (index, (a, e)) in split_top(b, open + 1, end, close, false).into_iter().enumerate() {
                let text = code.get(a..e).unwrap_or_default();
                match simple_binding(text, true).filter(|(n, _)| is_binding_name(n)) {
                    Some((name, at)) => {
                        let site = RustPatternSite { path: String::new(), index: Some(index), field: None };
                        emit(name, a + at, Some(site));
                    }
                    None => walk_pattern(code, a, e, close, None, &mut emit),
                }
            }
        }
        _ => walk_pattern(code, from, to, close, None, &mut emit),
    }
}
