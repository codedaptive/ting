//! `match_rust_self_path`: Self paths select the implementing type before its trait.

use resolve_rust_calls::rust_pick_method;
use resolve_rust_calls::rust_trait_of;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_types::rust_self_type;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_type_lookup::RustCallResult;
use resolve_rust_context::RustCx;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::NodeKind;

pub(crate) fn match_rust_self_path(method: &str, r: &UnresolvedRef, cx: RustCx) -> RustCallResult {
    let Some((name, path, trait_name, is_trait)) = rust_self_type(r, cx) else {
        return RustCallResult::NotApplicable;
    };
    let outside = !is_trait && rust_type_lookup(&name, &path, &r.file_path, 0, r, cx).1;
    let pick = |owner: &str, in_trait: bool| {
        let qualified = format!("{owner}::{method}");
        let all: Vec<_> = cx
            .ctx
            .get_nodes_by_name(method)
            .into_iter()
            .filter(|n| {
                n.language == Language::Rust
                    && matches!(
                        n.kind,
                        NodeKind::Method | NodeKind::Function | NodeKind::EnumMember
                    )
                    && (n.qualified_name == qualified
                        || n.qualified_name.ends_with(&format!("::{qualified}")))
                    && (!in_trait || rust_trait_of(n, cx).is_some_and(|t| t.name == owner))
                    && (in_trait || !outside || n.file_path == r.file_path)
                    && (trait_name.is_none() || n.id != r.from_node_id)
            })
            .collect();
        let inherent: Vec<_> = all
            .iter()
            .filter(|m| !is_rust_trait_impl_method(m, cx))
            .cloned()
            .collect();
        let pool = if !inherent.is_empty() {
            inherent
        } else if all.len() == 1 {
            all
        } else {
            vec![]
        };
        rust_pick_method(&pool, &[], r, 0.8, cx).map(|mut m| {
            m.resolved_by = ResolvedBy::QualifiedName;
            if cx
                .ctx
                .get_node_by_id(&m.target_node_id)
                .is_some_and(|n| n.file_path == r.file_path)
            {
                m.confidence = 0.9;
            }
            m
        })
    };
    let own = pick(&name, is_trait);
    let delegates = cx
        .ctx
        .get_node_by_id(&r.from_node_id)
        .is_some_and(|m| m.name == method);
    RustCallResult::Answer(own.or_else(|| {
        trait_name
            .as_ref()
            .filter(|_| !outside && !delegates)
            .and_then(|t| pick(&t, true))
    }))
}
