//! Receiver and scope decisions for Dart.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Dart references.
pub struct DartResolver<'a> {
    pub exact: &'a resolve_name_memo::ExactNameMemo,
}

impl LanguageResolver for DartResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Dart]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_method_ref(&r.reference_name), true)
    }

    fn before_name(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> resolve_language_api::Decision {
        use resolve_language_api::Decision;
        crate::decide_dart_reference::decide_dart_reference(r, ctx, self.exact)
            .map_or(Decision::NotApplicable, Decision::Answer)
    }

    fn exported(&self, method: &shared_model::Node, file: &str, ctx: &dyn ResolutionContext) -> bool {
        !crate::is_foreign_unnamed_dart_extension_member(method, file, ctx, self.exact)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        if fuzzy {
            return NameRules::default();
        }
        NameRules {
            admits: resolve_dart_scope::dart_exact_name_filter(r, ctx, self.exact),
            order: Some(Box::new(move |nodes| resolve_dart_scope::dart_rank(nodes, r, ctx, self.exact))),
        }
    }

    fn fuzzy_target(&self, n: &shared_model::Node, ctx: &dyn ResolutionContext) -> bool {
        crate::dart_extension_decl(n, ctx, self.exact) != Some(false)
    }
}
