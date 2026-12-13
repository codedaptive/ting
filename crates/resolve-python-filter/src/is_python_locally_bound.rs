//! `is_python_locally_bound`: whether a Python call's own function, or its module, binds the called name.

use std::sync::PoisonError;

use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether the function around `r`, or its module at top level, binds `r`'s name above `r`'s line (fork
/// `isPythonLocallyBound`/`pythonLocalBinding`, `name-matcher.ts:4809-4835`): the binding's 0-based line is before
/// `r`'s. The function is the innermost function or method of `r`'s file spanning its line (the first of the smallest
/// span), `None` at top level. `bound_below` gives the line from which that function, or the module, binds the name
/// (`python_file_bound_below`: `Some(-1)` everywhere, `None` nowhere). It is kept per file, function and name in
/// `memo.python`, so the same answer serves a call above the binding and one below it, and `bound_below` is asked
/// only on a miss.
pub(crate) fn is_python_locally_bound(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    bound_below: impl FnOnce(Option<&Node>) -> Option<i64>,
) -> bool {
    let func = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|f| {
            matches!(f.kind, NodeKind::Function | NodeKind::Method) && f.start_line <= r.line && f.end_line >= r.line
        })
        .min_by_key(|f| i64::from(f.end_line) - i64::from(f.start_line));
    let key = (r.file_path.clone(), func.as_ref().map_or_else(String::new, |f| f.id.clone()), r.reference_name.clone());
    let known = memo.python.bound_below.lock().unwrap_or_else(PoisonError::into_inner).get(&key).copied();
    let below = known.unwrap_or_else(|| {
        let below = bound_below(func.as_ref());
        memo.python.bound_below.lock().unwrap_or_else(PoisonError::into_inner).insert(key, below);
        below
    });
    below.is_some_and(|line| line < i64::from(r.line) - 1)
}
