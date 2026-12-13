//! `rust_type_method_fallback`: alias impls, provided traits and custom Deref follow the type's own methods.

use resolve_rust_calls::{rust_alias_impl_methods, rust_pick_method, rust_provided_method};
use crate::rust_typed_method_call::rust_typed_method_call;
use resolve_rust_types::rust_deref_target;
use resolve_rust_types::rust_read_type;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// `name` is the type's declared name, past any `use … as`, and `files` its selected owners' files (the fork's
/// `lookup.name` and `typeFiles`). A Deref target's own answer is returned as it is (fork 12003): an unread target
/// leaves the decision open.
pub(crate) fn rust_type_method_fallback(
    name: &str,
    files: &[String],
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<Option<ResolvedRef>> {
    let aliases = rust_alias_impl_methods(name, method, cx);
    if !aliases.is_empty() {
        return Some(rust_pick_method(&aliases, files, r, 0.85, cx));
    }
    if let Some(provided) = rust_provided_method(Some(name), files, &[], method, r, cx) {
        return Some(provided);
    }
    // Share the lookup depth budget to terminate cyclic Deref/alias evidence without guessing a target.
    if depth < 3 {
        if let Some(target) = rust_deref_target(name, files, cx) {
            return rust_typed_method_call(
                &rust_read_type(&target, r, cx),
                method,
                r,
                cx,
                depth + 1,
            );
        }
    }
    Some(None)
}
