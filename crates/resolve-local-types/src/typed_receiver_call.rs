//! `typed_receiver_call`: a member call on a receiver whose declaration gives its type.

use resolve_method_on_type::TypeSearch;
use resolve_receiver_words::is_method_owner_kind;
use resolve_method_owners::is_undeclared_type_name;
use resolve_base_model::context::ResolutionContext;
use resolve_method_on_type::resolve_method_on_pinned_type;
use crate::infer_local_receiver_type;
use resolve_member_types::infer_member_receiver_type;
use resolve_member_types::is_member_typed_language;
use resolve_member_types::type_parameter_bound;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

/// A local type, else a member type and its generic bound. Outer `None` means no evidence; `Some(None)` is a built-in
/// member or an unbounded type parameter, which cannot name a project method. The JS family and Python read locals
/// only.
fn inferred_receiver(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let member_typed = is_member_typed_language(r.language);
    let mut inferred = infer_local_receiver_type(receiver, r, ctx);
    if inferred.is_none() && member_typed {
        inferred = infer_member_receiver_type(receiver, r, ctx);
        if inferred
            .as_deref()
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_lowercase()))
        {
            return Some(None);
        }
    }
    let type_name = inferred?;
    if member_typed
        && !ctx
            .get_nodes_by_name(&type_name)
            .iter()
            .any(is_method_owner_kind)
    {
        if let Some(bound) = type_parameter_bound(&type_name, r, ctx) {
            return Some(bound);
        }
    }
    Some(Some(type_name))
}

/// A dotted call's receiver typed by its declaration, and the method looked up on that type (fork `matchMethodCall`'s
/// inference block): a local or parameter, else (member-typed languages) a field/property or its type-parameter bound.
/// A decided miss stops the receiver guesses, while absent evidence leaves them open.
/// A script type can be pinned to an import. Ruby can inherit an instance method.
#[allow(clippy::too_many_arguments)]
pub fn typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    resolver: &dyn resolve_language_api::LanguageResolver,
) -> Option<Option<ResolvedRef>> {
    let Some(type_name) = inferred_receiver(receiver, r, ctx)? else {
        return Some(None);
    };
    let js = matches!(
        r.language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    );
    if js && type_name.ends_with(']') {
        return None;
    }
    let Some((pinned, builtin)) = resolver.type_site(receiver, &type_name, r, ctx) else {
        return Some(None);
    };
    let found = resolve_method_on_pinned_type(
        &type_name, method, r, ctx, TypeSearch { memo: swift, resolver: Some(resolver) }, 0.9, ResolvedBy::InstanceMethod, pinned.as_deref(),
    );
    if found.is_none() && r.language == Language::Ruby
        && resolve_method_on_type::methods_of(&type_name, method, r, ctx).is_empty()
    {
        if let Some(inherited) = resolver.instance(&type_name, method, r, ctx) {
            return Some(Some(ResolvedRef::new(r, &inherited.id, 0.9, ResolvedBy::InstanceMethod)));
        }
    }
    if found.is_some() {
        return Some(found);
    }
    if builtin {
        return Some(None);
    }
    let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
    is_undeclared_type_name(simple, r, ctx).then_some(None)
}
