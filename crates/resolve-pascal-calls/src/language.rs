//! Receiver and scope decisions for Pascal.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Pascal references.
pub struct PascalResolver;

impl LanguageResolver for PascalResolver {
    fn languages(&self) -> &[Language] {
        &[Language::Pascal]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_method_ref(&r.reference_name), false)
    }
}
