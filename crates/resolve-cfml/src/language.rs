//! Receiver and scope decisions for Cfml.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Cfml references.
pub struct CfmlResolver<'a>(pub &'a resolve_name_memo::ExactNameMemo);

impl LanguageResolver for CfmlResolver<'_> {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        &[Language::Cfml, Language::Cfscript]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_method_ref(&r.reference_name), true)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, _fuzzy: bool) -> NameRules<'a> {
        NameRules { admits: crate::cfml_exact_name_filter::cfml_exact_name_filter(r, ctx, self.0), order: None }
    }
}
