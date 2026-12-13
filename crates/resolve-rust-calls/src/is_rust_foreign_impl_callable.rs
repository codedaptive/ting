//! `is_rust_foreign_impl_callable`: std inherent functions cannot target a project's trait impl.

use crate::rust_first_arg_is::rust_first_arg_is;
use crate::rust_trait_in_scope::rust_trait_in_scope;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_type_lookup::rust_is_std_type;
use resolve_rust_type_lookup::rust_std_methods;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub fn is_rust_foreign_impl_callable(target: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    if target.language != Language::Rust || target.kind != NodeKind::Method {
        return true;
    }
    let owner = target
        .qualified_name
        .rsplit_once("::")
        .map_or("", |p| p.0.rsplit("::").next().unwrap_or_default());
    let project = |name: &str| {
        cx.ctx.get_nodes_by_name(name).iter().any(|n| {
            n.language == Language::Rust
                && matches!(
                    n.kind,
                    NodeKind::Struct
                        | NodeKind::Enum
                        | NodeKind::Union
                        | NodeKind::TypeAlias
                        | NodeKind::Trait
                )
        })
    };
    if !rust_is_std_type(owner) || project(owner) {
        return true;
    }
    let Some(h) = rust_trait_impl_header(target, cx) else {
        return true;
    };
    if h.self_ty != owner || h.trait_name.is_empty() {
        return true;
    }
    if rust_std_methods(owner, &target.name, false) {
        return false;
    }
    if cx
        .ctx
        .get_nodes_by_name(&h.trait_name)
        .iter()
        .any(|n| n.language == Language::Rust && n.kind == NodeKind::Trait)
    {
        return rust_trait_in_scope(&h.trait_name, r, target, cx);
    }
    h.trait_args
        .iter()
        .find(|a| project(a))
        .is_none_or(|a| rust_first_arg_is(a, r, cx))
}
