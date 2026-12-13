//! `match_rust_self_field_call`: self's field is typed from its struct, never a method-name guess.

use resolve_rust_dispatch::rust_typed_method_call;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_base_cache::owned_captures;
use resolve_rust_types::rust_read_type;
use resolve_rust_values::rust_field_value;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn match_rust_self_field_call(
    field: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    if owned_captures(r"^(?:[A-Za-z_]\w*|\d+)$", field).is_none() {
        return None;
    }
    let scopes = rust_scopes_of(&r.file_path, cx)?;
    let written = rust_field_value("self", field, rust_ref_offset(r, cx), &scopes, r, cx, 0)?;
    rust_typed_method_call(&rust_read_type(&written, r, cx), method, r, cx, 0).flatten()
}
