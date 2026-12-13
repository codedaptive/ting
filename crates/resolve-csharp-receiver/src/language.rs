//! Receiver and scope decisions for Csharp.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use crate::csharp_receiver_guesses::csharp_receiver_guesses;
use resolve_csharp_visibility::is_csharp_built_in_receiver;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Csharp references.
pub struct CsharpResolver<'a> {
    pub swift: &'a resolve_type_memo::SwiftMemo,
    pub exact: &'a resolve_name_memo::ExactNameMemo,
}

impl LanguageResolver for CsharpResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Csharp, Language::Razor]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        if r.language == Language::Razor {
            return (search.class)();
        }
        let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
        if dotted {
            if let Some(answer) = (search.typed)(receiver, method) {
                return answer;
            }
        }
        let declared = dotted && is_csharp_built_in_receiver(receiver, r, ctx);
        csharp_receiver_guesses(receiver, method, declared, r, ctx, self.exact, self.swift, search)
    }

    fn classes(&self, classes: Vec<shared_model::Node>, name: &str, r: &UnresolvedRef,
               ctx: &dyn ResolutionContext, capitalized: bool) -> Vec<shared_model::Node> {
        if capitalized { classes } else { resolve_csharp_visibility::csharp_visible_first(classes, name, r, ctx, self.exact) }
    }

    fn restrict(&self, methods: &mut Vec<shared_model::Node>, owner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) {
        if is_csharp_built_in_receiver(owner, r, ctx) {
            methods.retain(|m| resolve_csharp_visibility::is_csharp_extension_method(m, ctx, self.exact));
        }
    }

    fn recursive(&self, method: &shared_model::Node, owner: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        resolve_csharp_visibility::is_csharp_extension_element_call(method, owner, r, ctx, self.exact)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        if fuzzy {
            return NameRules::default();
        }
        NameRules { admits: resolve_csharp_visibility::csharp_exact_name_filter(r, ctx, self.exact), order: None }
    }
}
