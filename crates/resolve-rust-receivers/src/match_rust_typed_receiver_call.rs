//! `match_rust_typed_receiver_call`: binding scope decides both successful and authoritative absent targets.

use resolve_rust_dispatch::rust_typed_method_call;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_bindings::rust_binding_at;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::RustCallResult;
use resolve_rust_values::rust_binding_type;
use resolve_rust_context::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn match_rust_typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustCallResult {
    let Some(scopes) = rust_scopes_of(&r.file_path, cx) else {
        return RustCallResult::NotApplicable;
    };
    let Some((b, ambiguous)) = rust_binding_at(&scopes, receiver, rust_ref_offset(r, cx)) else {
        return RustCallResult::NotApplicable;
    };
    let unread = RustCallResult::Unread(scopes.line_starts.partition_point(|s| *s <= b.at));
    if ambiguous {
        return unread;
    }
    let Some(written) = rust_binding_type(b, &scopes, r, cx, 0) else {
        return unread;
    };
    match rust_typed_method_call(&rust_read_type(&written, r, cx), method, r, cx, 0) {
        Some(result) => RustCallResult::Answer(result),
        None => unread,
    }
}
