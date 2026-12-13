//! Receiver and scope decisions for Vb.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Vb references.
pub struct VbResolver;

impl LanguageResolver for VbResolver {
    fn languages(&self) -> &[Language] {
        &[Language::Vbnet]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        let (owner, method, dotted) = split_method_ref(&r.reference_name)?;
        if dotted {
            let standard = |name: &str| resolve_standard_methods::is_std_method_name(Language::Vbnet, name);
            if let Some(answer) = crate::match_vb_typed_call(owner, method, r, ctx, &standard) {
                return answer;
            }
        }
        (search.guess)(owner, method, dotted)
    }

    fn classes(&self, classes: Vec<shared_model::Node>, _: &str, r: &UnresolvedRef,
               ctx: &dyn ResolutionContext, capitalized: bool) -> Vec<shared_model::Node> {
        if capitalized { classes } else { resolve_vbnet_source::prefer_vb_project(classes, r, ctx) }
    }

    fn tie(&self, methods: Vec<shared_model::Node>, r: &UnresolvedRef,
           ctx: &dyn ResolutionContext) -> Option<shared_model::Node> {
        resolve_vbnet_source::break_vb_tie(methods, r, ctx)
    }
}
