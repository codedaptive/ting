//! `rust_site_type`: a bound pattern name has its variant or struct field's declared type.

use crate::rust_declared_fields::rust_declared_fields;
use crate::rust_tuple_field::rust_tuple_field;
use crate::rust_value_type::rust_value_type;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_tokens::split_rust_top_level;
use resolve_scope_data::RustPatternSite;
use resolve_scope_data::RustScopes;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::rust_read_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_types::RustTypeKind;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

pub(crate) fn rust_site_type(
    site: &RustPatternSite,
    scrutinee: Option<&str>,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if site.path.is_empty() {
        return rust_tuple_field(
            &rust_value_type(scrutinee?, at, scopes, r, cx, depth + 1)?,
            site.index?,
        );
    }
    let path: Vec<String> = site.path.split("::").map(String::from).collect();
    let last = path.last()?;
    if path.len() == 1 && matches!(last.as_str(), "Some" | "Ok" | "Err") {
        if site.index != Some(0) {
            return None;
        }
        let value = rust_value_type(scrutinee?, at, scopes, r, cx, depth + 1)?;
        let (_, name, args) = rust_path_head(
            value
                .text
                .trim_start_matches('&')
                .trim_start()
                .trim_start_matches("mut "),
        )?;
        let parts = split_rust_top_level(&args, b',');
        let index = match (last.as_str(), name.as_str()) {
            ("Some", "Option") | ("Ok", "Result") => 0,
            ("Err", "Result") => 1,
            _ => return None,
        };
        return Some(RustWrittenType {
            text: parts.get(index)?.to_string(),
            ..value
        });
    }
    let (owner, decl) = pattern_declaration(&path, at, r, cx)?;
    let fields = rust_declared_fields(&decl, cx)?;
    let text = if let Some(index) = site.index {
        fields.tuple.get(index)?
    } else {
        fields.named.get(site.field.as_ref()?)?
    };
    let own_scopes = rust_scopes_of(&decl.file_path, cx)?;
    Some(RustWrittenType {
        text: text.clone(),
        file: decl.file_path.clone(),
        at: rust_node_offset(&decl, &own_scopes.line_starts, cx),
        self_ty: Some(owner.name.clone()),
        generics: Some(rust_declared_fields(&owner, cx)?.generics),
        ..Default::default()
    })
}

/// The owner and declaration a variant or struct pattern's path names (fork `rustPatternDeclaration`,
/// name-matcher.ts:12998-13018). A variant reads its owner path as a type, so `Self` is the enclosing impl's enum, and
/// the owner must be an enum; a one-segment path names a struct only, so a bare enum name has no type.
fn pattern_declaration(
    path: &[String],
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<(shared_model::Node, shared_model::Node)> {
    let last = path.last()?;
    if path.len() == 1 {
        let structs = only_kind(
            rust_type_lookup(last, &[], &r.file_path, at, r, cx).0,
            NodeKind::Struct,
        )?;
        return Some((structs.clone(), structs));
    }
    let read = rust_read_type(
        &RustWrittenType {
            text: path[..path.len() - 1].join("::"),
            file: r.file_path.clone(),
            at,
            ..Default::default()
        },
        r,
        cx,
    );
    let RustTypeKind::Named { name, path: owner_path, .. } = &read.kind else {
        return None;
    };
    let owner = only_kind(
        rust_type_lookup(name, owner_path, &read.written.file, read.written.at, r, cx).0,
        NodeKind::Enum,
    )?;
    let decl = cx
        .ctx
        .get_nodes_in_file(&owner.file_path)
        .into_iter()
        .find(|n| {
            n.kind == NodeKind::EnumMember
                && n.qualified_name == format!("{}::{last}", owner.qualified_name)
        })?;
    Some((owner, decl))
}

/// The one node of `kind` among `nodes`; none or several of that kind is no declaration.
fn only_kind(nodes: Vec<shared_model::Node>, kind: NodeKind) -> Option<shared_model::Node> {
    let mut of_kind = nodes.into_iter().filter(|n| n.kind == kind);
    let one = of_kind.next()?;
    of_kind.next().is_none().then_some(one)
}
