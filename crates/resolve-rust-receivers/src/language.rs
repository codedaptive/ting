//! Receiver and scope decisions for Rust.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use resolve_receiver_words::is_rust_module_item_kind;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_context::RustCx;
use resolve_scope_data::RustMemo;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Rust references.
pub struct RustResolver<'a> {
    pub swift: &'a resolve_type_memo::SwiftMemo,
    pub rust: &'a resolve_scope_data::RustMemo,
}

impl LanguageResolver for RustResolver<'_> {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        &[Language::Rust]
    }

    fn typed_methods(&self, matches: Vec<Node>, type_name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
        if matches.len() <= 1 {
            return matches;
        }
        let memo = RustMemo::default();
        let inherent: Vec<_> = matches
            .iter()
            .filter(|m| !is_rust_trait_impl_method(m, RustCx { ctx, memo: &memo }))
            .cloned()
            .collect();
        if inherent.is_empty() || inherent.len() == matches.len() {
            return matches;
        }
        let declared = ctx
            .get_nodes_by_name(type_name)
            .iter()
            .filter(|n| {
                n.language == Language::Rust
                    && is_rust_module_item_kind(n.kind)
                    && !matches!(
                        n.kind,
                        NodeKind::Function | NodeKind::Variable | NodeKind::Constant
                    )
            })
            .count();
        if declared <= 1 {
            inherent
        } else {
            matches
        }
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        let (owner, method, dotted) = split_method_ref(&r.reference_name)?;
        if dotted {
            let typed = crate::rust_shared_receiver_call::rust_shared_receiver_call(
                owner, method, r, ctx, self, search.binding_line,
            );
            if let Some(answer) = typed {
                return answer;
            }
        }
        (search.guess)(owner, method, dotted)
    }

    fn before_name(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> resolve_language_api::Decision {
        crate::match_rust_call(r, resolve_rust_context::RustCx { ctx, memo: self.rust })
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, _fuzzy: bool) -> NameRules<'a> {
        use resolve_rust_call_shape::{is_rust_call_target, rust_call_shape};
        use resolve_rust_context::RustCx;
        use resolve_rust_scope::is_rust_name_in_scope;
        use resolve_standard_methods::rust_std_method_name;
        let bare = resolve_base_cache::owned_captures(r"^[A-Za-z_][A-Za-z0-9_]*$", &r.reference_name).is_some();
        let shape = rust_call_shape(r, ctx);
        let cx = RustCx { ctx, memo: self.rust };
        NameRules {
            admits: Some(Box::new(move |n| {
                (!bare || is_rust_name_in_scope(n, r, cx))
                    && is_rust_call_target(n, shape.as_ref(), rust_std_method_name(&n.name))
            })),
            order: None,
        }
    }
}
