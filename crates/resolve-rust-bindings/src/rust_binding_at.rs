//! `rust_binding_at`: the binding of a name in scope at an offset.

use crate::read_rust_bindings::read_rust_bindings;
use resolve_rust_blocks::RustBinding;
use resolve_rust_blocks::RustBindingKind;
use resolve_rust_blocks::RustScopes;

/// The binding of `name` in scope at `offset`, the innermost and latest one, and whether it is ambiguous: a name an
/// alternative pattern binds more than once over the same span (`A(x) | B(x)`) (the fork's `rustBindingAt`). The
/// file's bindings are read on the first call.
pub fn rust_binding_at<'s>(
    scopes: &'s RustScopes,
    name: &str,
    offset: usize,
) -> Option<(&'s RustBinding, bool)> {
    let list = scopes.bindings.get_or_init(|| read_rust_bindings(scopes)).get(name)?;
    let mut best: Option<&RustBinding> = None;
    for b in list {
        if offset >= b.from && offset < b.to && best.is_none_or(|x| b.at > x.at) {
            best = Some(b);
        }
    }
    let best = best?;
    let repeatable = matches!(
        best.kind,
        RustBindingKind::Arm | RustBindingKind::Cond | RustBindingKind::Let
    );
    let ambiguous = repeatable
        && list.iter().any(|b| {
            !std::ptr::eq(b, best) && b.from == best.from && b.to == best.to && b.kind == best.kind
        });
    Some((best, ambiguous))
}
