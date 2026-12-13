//! Receiver and scope decisions for Jvm.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Jvm references.
pub struct JvmResolver<'a> {
    pub exact: &'a resolve_name_memo::ExactNameMemo,
    pub swift: &'a resolve_type_memo::SwiftMemo,
}

impl LanguageResolver for JvmResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Java, Language::Kotlin, Language::Scala]
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        (search.class)().or_else(|| {
            if r.language == Language::Java {
                return None;
            }
            let (owner, method, dotted) = split_method_ref(&r.reference_name)?;
            (search.guess)(owner, method, dotted)
        })
    }

    fn priority(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        crate::match_jvm_receiver_call(r, ctx, self.swift)
    }

    fn retarget(&self, found: ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> ResolvedRef {
        crate::retarget_self_overload::retarget_self_overload(found, r, ctx)
    }

    fn in_scope(&self, n: &shared_model::Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        r.language != Language::Kotlin
            || crate::is_kotlin_extension_in_scope::is_kotlin_extension_in_scope(n, r, ctx, self.exact)
    }

    fn primitive(&self, n: &shared_model::Node, r: &UnresolvedRef) -> bool {
        crate::is_kotlin_number_bitwise::is_kotlin_number_bitwise(n, r)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        let admits = match r.language {
            Language::Java if !fuzzy => resolve_java_scope::java_exact_name_filter(r, ctx, self.exact),
            Language::Scala if !fuzzy => resolve_scala_scope::scala_exact_name_filter(r, ctx, self.exact),
            _ => None,
        };
        NameRules { admits, order: None }
    }
}
