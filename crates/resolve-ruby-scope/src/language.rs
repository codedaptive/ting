//! Receiver and scope decisions for Ruby.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_ruby_method_ref;
/// Select the searches used by Ruby references.
pub struct RubyResolver<'a> {
    pub memo: &'a resolve_type_memo::RubyMemo,
}

impl LanguageResolver for RubyResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Ruby]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_ruby_method_ref(&r.reference_name), false)
    }

    fn typed_methods(&self, methods: Vec<shared_model::Node>, _: &str, _: &dyn ResolutionContext) -> Vec<shared_model::Node> {
        crate::ruby_methods_of_kind_first(methods, Some(crate::RubyMethodKind::Instance))
    }

    fn classes(&self, classes: Vec<shared_model::Node>, name: &str, r: &UnresolvedRef,
               ctx: &dyn ResolutionContext, capitalized: bool) -> Vec<shared_model::Node> {
        if !capitalized || classes.len() < 2 {
            return classes;
        }
        let looked = crate::ruby_constant_qn(name, &crate::ruby_scope_at(r, ctx, self.memo), ctx);
        let (found, rest): (Vec<_>, Vec<_>) = classes.into_iter().partition(|c| c.qualified_name == looked);
        found.into_iter().chain(rest).collect()
    }

    fn methods(&self, methods: Vec<shared_model::Node>, class_call: bool) -> Vec<shared_model::Node> {
        crate::ruby_methods_of_kind_first(methods, class_call.then_some(crate::RubyMethodKind::Class))
    }

    fn ancestor(&self, class: &shared_model::Node, method: &str, ctx: &dyn ResolutionContext,
                class_call: bool) -> Option<Option<shared_model::Node>> {
        let kind = class_call.then_some(crate::RubyMethodKind::Class);
        Some(crate::ruby_ancestor_method(&class.qualified_name, method, ctx, self.memo, kind))
    }

    fn instance(&self, owner: &str, method: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<shared_model::Node> {
        crate::ruby_instance_method_of(owner, method, r, ctx, self.memo)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        if fuzzy || !crate::is_ruby_bare_call(r) {
            return NameRules::default();
        }
        NameRules {
            admits: crate::ruby_exact_name_filter(r, ctx, self.memo),
            order: Some(Box::new(move |nodes| crate::ruby_methods_of_caller_kind(nodes, r, ctx))),
        }
    }
}
