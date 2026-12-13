//! `rust_field_value`: fields are read where their struct is declared, with impl bounds for self fields.

use crate::rust_declared_fields::rust_declared_fields;
use crate::rust_local_type::rust_local_type;
use crate::rust_tuple_field::rust_tuple_field;
use crate::rust_value_type::rust_value_type;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_scope_data::RustScopes;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

pub fn rust_field_value(
    receiver: &str,
    field: &str,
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
    if let Some(value) = field
        .parse::<usize>()
        .ok()
        .and_then(|index| rust_tuple_field(&written, index))
    {
        return Some(value);
    }
    let RustTypeKind::Named { name, path, .. } = read.kind else {
        return None;
    };
    let structs: Vec<_> =
        rust_type_lookup(&name, &path, &read.written.file, read.written.at, r, cx)
            .0
            .into_iter()
            .filter(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Union))
            .collect();
    if structs.len() != 1 {
        return None;
    }
    let decl = &structs[0];
    let fields = rust_declared_fields(decl, cx)?;
    let text = if let Ok(index) = field.parse::<usize>() {
        fields.tuple.get(index)?
    } else {
        fields.named.get(field)?
    };
    let own = rust_scopes_of(&decl.file_path, cx)?;
    let mut value = RustWrittenType {
        text: text.clone(),
        file: decl.file_path.clone(),
        at: rust_node_offset(decl, &own.line_starts, cx),
        self_ty: Some(decl.name.clone()),
        generics: Some(fields.generics.clone()),
        ..Default::default()
    };
    if receiver.trim() != "self" {
        return Some(value);
    }
    value.bounds = crate::rust_self_param_bounds::rust_self_param_bounds(&fields.generics, scopes, at, &r.file_path);
    Some(value)
}
