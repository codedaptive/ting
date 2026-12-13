//! `rust_method_return`: a method call's value has its selected method's return type.

use crate::rust_future_output::rust_future_output;
use crate::rust_local_type::rust_local_type;
use crate::rust_return_instance::rust_return_instance;
use crate::rust_signature_type::rust_signature_type;
use crate::rust_value_effects::rust_unwrapped;
use crate::rust_value_type::rust_value_type;
use resolve_rust_dispatch::rust_typed_method_call;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_scope_data::RustScopes;
use resolve_rust_types::rust_read_type;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn rust_method_return(
    receiver: &str,
    method: &str,
    turbofish: Option<&str>,
    unwraps: usize,
    awaits: usize,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    let written = if receiver.trim() == "self" {
        RustWrittenType {
            text: "Self".into(),
            file: r.file_path.clone(),
            at,
            ..Default::default()
        }
    } else if receiver
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        rust_local_type(receiver, at, scopes, r, cx, depth)?
    } else {
        rust_value_type(receiver, at, scopes, r, cx, depth + 1)?
    };
    let read = rust_read_type(&written, r, cx);
    let result = rust_typed_method_call(&read, method, r, cx, 0)??;
    let target = cx.ctx.get_node_by_id(&result.target_node_id)?;
    let mut made = rust_return_instance(
        rust_signature_type(&target, cx)?,
        &target,
        turbofish,
        &read,
        at,
        r,
        cx,
    );
    let own = rust_scopes_of(&target.file_path, cx)?;
    let start = rust_node_offset(&target, &own.line_starts, cx);
    let head = own
        .code
        .get(start..)
        .unwrap_or_default()
        .split("fn")
        .next()
        .unwrap_or_default();
    let is_async = head.split_whitespace().any(|w| w == "async");
    if awaits > 1 || (awaits == 0 && is_async) {
        return None;
    }
    if awaits == 1 && !is_async {
        made = rust_future_output(made)?;
    }
    rust_unwrapped(made, unwraps)
}
