//! `csharp_receiver_guesses`: a C# member call no typed receiver decided, guessed from the receiver's and method's
//! names.

use resolve_method_on_type::TypeSearch;
use crate::csharp_using_alias::csharp_using_alias;
use resolve_receiver_words::{keeps_type_receiver_open, names_external_type};
use resolve_method_on_type::resolve_method_on_type;
use resolve_name_memo::ExactNameMemo;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

/// The keyword types a C# receiver may be written as (`string.Equals(…)`, `object.ReferenceEquals(…)`; fork
/// name-matcher.ts:25227).
const KEYWORD_TYPES: [&str; 15] = [
    "string", "object", "int", "long", "short", "byte", "bool", "char", "double", "float", "decimal", "uint", "ulong",
    "ushort", "sbyte",
];

/// The fork's `matchMethodCall` after its typed step as it runs for C# (name-matcher.ts:25106-25542), in its order: a
/// receiver naming a class (`class_receiver_strategy`, :25106-25175); a receiver the calling file aliases with
/// `using A = Some.Type;` (`csharp_using_alias`, :25206-25209) is that type, whose method answers alone (0.9,
/// instance-method), an edge or none; a receiver written as an outside type stops here unless a same-family type of
/// that name keeps it open (`names_external_type`, `keeps_type_receiver_open`, :25214-25220); so does a keyword type
/// (:25227-25229); a receiver named after a class (`capitalized_receiver_strategy`, :25242-25294), skipped when
/// `declared`, the receiver being a local of a built-in type (`declaredReceiver`, :24833, :25245); then a guess by the
/// method's name (`method_name_strategy`, :25314-25542).
pub(crate) fn csharp_receiver_guesses(
    receiver: &str,
    method: &str,
    declared: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    search: &resolve_language_api::Searches<'_>,
) -> Option<ResolvedRef> {
    if let Some(found) = (search.by_class)(receiver, method) {
        return Some(found);
    }
    if let Some(aliased) = csharp_using_alias(receiver, r, ctx, exact) {
        return resolve_method_on_type(&aliased, method, r, ctx, TypeSearch { memo: swift, resolver: None }, 0.9, ResolvedBy::InstanceMethod);
    }
    if names_external_type(receiver, r.language)
        && !ctx.get_nodes_by_name(receiver).iter().any(|n| {
            same_language_family(n.language, r.language) && keeps_type_receiver_open(n.kind, r.language)
        })
    {
        return None;
    }
    if KEYWORD_TYPES.contains(&receiver) {
        return None;
    }
    let capitalized = if declared { None } else { (search.capitalized)(receiver, method) };
    capitalized.or_else(|| (search.by_method)(receiver, method))
}
