//! `rust_alias_impl_methods`: inherent impls on aliases remain indexed under the alias's owner name.

use crate::rust_trait_of::rust_trait_of;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_types::rust_alias_target;
use resolve_rust_types::rust_path_head;
use resolve_rust_context::RustCx;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub fn rust_alias_impl_methods(name: &str, method: &str, cx: RustCx) -> Vec<Node> {
    cx.ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|m| {
            m.language == Language::Rust
                && m.kind == NodeKind::Method
                && !is_rust_trait_impl_method(m, cx)
                && rust_trait_of(m, cx).is_none()
        })
        .filter(|m| {
            let owner = m.qualified_name.rsplit_once("::").map_or("", |p| p.0);
            owner != name
                && cx.ctx.get_nodes_by_name(owner).iter().any(|a| {
                    a.kind == NodeKind::TypeAlias
                        && rust_alias_target(a, cx).is_some_and(|t| {
                            rust_path_head(&t.text).is_some_and(|(_, n, _)| n == name)
                        })
                })
        })
        .collect()
}
