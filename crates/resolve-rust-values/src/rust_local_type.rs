//! `rust_local_type`: only the binding visible at this source site supplies its type.

use crate::rust_binding_type::rust_binding_type;
use resolve_rust_bindings::rust_binding_at;
use resolve_scope_data::RustScopes;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn rust_local_type(
    name: &str,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if depth > 3 {
        return None;
    }
    let (binding, ambiguous) = rust_binding_at(scopes, name, at)?;
    if ambiguous {
        return None;
    }
    rust_binding_type(binding, scopes, r, cx, depth + 1)
}
