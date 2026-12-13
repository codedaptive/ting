//! Receiver and scope decisions for Php.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
use crate::php_receiver_guesses::php_receiver_guesses;
use crate::php_this_property_call::php_this_property_call;
use resolve_php::php_typed_receiver;
/// Select the searches used by Php references.
pub struct PhpResolver<'a> {
    pub exact: &'a resolve_name_memo::ExactNameMemo,
    pub swift: &'a resolve_type_memo::SwiftMemo,
}

impl LanguageResolver for PhpResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Php]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        if let Some(answer) = php_this_property_call(r, ctx, self.swift) {
            return answer;
        }
        let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
        let declared = if dotted {
            match php_typed_receiver(receiver, method, r, ctx, self.swift) {
                (Some(answer), _) => return answer,
                (None, declared) => declared,
            }
        } else {
            false
        };
        php_receiver_guesses(receiver, method, declared, r, ctx, search)
    }

    fn reaches(&self, receiver: &str, method: &shared_model::Node, ctx: &dyn ResolutionContext) -> bool {
        resolve_php::php_receiver_reaches(receiver, method, ctx)
    }

    fn classes(&self, classes: Vec<shared_model::Node>, _: &str, r: &UnresolvedRef,
               ctx: &dyn ResolutionContext, _: bool) -> Vec<shared_model::Node> {
        let (named, rest): (Vec<_>, Vec<_>) = classes.into_iter()
            .partition(|c| resolve_php::php_file_names_class(c, &r.file_path, ctx));
        named.into_iter().chain(rest).collect()
    }

    fn ancestor(&self, class: &shared_model::Node, method: &str, ctx: &dyn ResolutionContext,
                _: bool) -> Option<Option<shared_model::Node>> {
        Some(resolve_php::php_ancestor_method(class, method, ctx))
    }

    fn facade(&self, class: &shared_model::Node, method: &str, ctx: &dyn ResolutionContext) -> Option<shared_model::Node> {
        resolve_php::php_facade_method(class, method, ctx)
    }

    fn unnamed(&self, class: &shared_model::Node, method: &str, unique: bool, r: &UnresolvedRef,
               ctx: &dyn ResolutionContext) -> Option<Option<shared_model::Node>> {
        (!resolve_php::php_file_names_class(class, &r.file_path, ctx))
            .then(|| resolve_php::php_unnamed_class_method(class, method, unique, ctx))
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        if fuzzy {
            return NameRules::default();
        }
        NameRules { admits: crate::php_exact_name_filter::php_exact_name_filter(r, ctx, self.exact), order: None }
    }
}
