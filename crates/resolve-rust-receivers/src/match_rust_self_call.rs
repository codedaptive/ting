//! `match_rust_self_call`: the caller's owner and impl select self calls exclusively.

use resolve_rust_call_shape::rust_self_wrapper;
use resolve_rust_calls::rust_methods_named;
use resolve_rust_calls::rust_through_wrapper;
use resolve_rust_context::rust_lines_of;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_impls::rust_impl_line_at;
use resolve_rust_types::rust_self_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_context::RustCx;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub(crate) fn match_rust_self_call(
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    let caller = cx.ctx.get_node_by_id(&r.from_node_id)?;
    let owner = caller.qualified_name.rsplit_once("::")?.0;
    let mut owned = rust_methods_named(owner, method, cx);
    let owners: Vec<_> = cx
        .ctx
        .get_nodes_by_qualified_name(owner)
        .into_iter()
        .filter(|n| {
            n.language == Language::Rust
                && matches!(
                    n.kind,
                    NodeKind::Struct
                        | NodeKind::Enum
                        | NodeKind::Union
                        | NodeKind::Trait
                        | NodeKind::Class
                )
        })
        .collect();
    if owners.len() > 1 {
        if owners
            .iter()
            .filter(|n| n.file_path == caller.file_path)
            .count()
            != 1
        {
            return None;
        }
        owned.retain(|m| m.file_path == caller.file_path);
    }
    if rust_lines_of(&r.file_path, cx)
        .and_then(|lines| {
            lines
                .get(usize::try_from(r.line.saturating_sub(1)).unwrap_or(0))
                .cloned()
        })
        .is_some_and(|line| {
            line.get(rust_byte_column(&line, r.column)..)
                .is_some_and(|t| t.starts_with('(') && t.contains(&format!("self.{method})")))
        })
    {
        return None;
    }
    if caller.name == method && is_rust_trait_impl_method(&caller, cx) {
        let inherent: Vec<_> = owned
            .iter()
            .filter(|m| !is_rust_trait_impl_method(m, cx))
            .cloned()
            .collect();
        if !inherent.is_empty() {
            owned = inherent;
        } else {
            let (name, path, _, _) = rust_self_type(r, cx)?;
            if rust_type_lookup(&name, &path, &r.file_path, 0, r, cx).1 {
                return None;
            }
        }
    }
    if let Some(wrapper) = rust_self_wrapper(&caller) {
        owned = rust_through_wrapper(&wrapper, method, owned, owner.rsplit("::").next(), cx);
    }
    if owned.len() > 1 {
        owned = narrowed(owned, r, cx);
    }
    (owned.len() == 1).then(|| ResolvedRef::new(r, &owned[0].id, 0.9, ResolvedBy::QualifiedName))
}

/// Several candidates: the inherent ones, else those of the caller's own impl block.
fn narrowed(owned: Vec<Node>, r: &UnresolvedRef, cx: RustCx) -> Vec<Node> {
    let inherent: Vec<_> = owned
        .iter()
        .filter(|m| !is_rust_trait_impl_method(m, cx))
        .cloned()
        .collect();
    if !inherent.is_empty() {
        return inherent;
    }
    let line = rust_impl_line_at(&r.file_path, r.line, cx);
    owned
        .into_iter()
        .filter(|m| {
            m.file_path == r.file_path && rust_impl_line_at(&m.file_path, m.start_line, cx) == line
        })
        .collect()
}
