//! Receiver and scope decisions for Objc.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
use crate::objc_receiver_call::objc_receiver_call;
/// Select the searches used by Objc references.
pub struct ObjcResolver<'a> {
    pub swift: &'a resolve_type_memo::SwiftMemo,
}

impl LanguageResolver for ObjcResolver<'_> {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        &[Language::Objc]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        let split = split_method_ref(&r.reference_name);
        if let Some((owner, method, true)) = split {
            if let Some(answer) = objc_receiver_call(owner, method, r, ctx, self.swift) {
                return answer;
            }
        }
        (search.class)().or_else(|| {
            let (owner, method, dotted) = split?;
            (search.guess)(owner, method, dotted)
        })
    }

    fn reaches(&self, receiver: &str, method: &shared_model::Node, ctx: &dyn ResolutionContext) -> bool {
        crate::objc_receiver_reaches(receiver, method, ctx)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, _fuzzy: bool) -> NameRules<'a> {
        let site = crate::ObjcSite::read(r, ctx);
        NameRules { admits: Some(Box::new(move |n| site.admits(n))), order: None }
    }
}
