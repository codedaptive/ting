//! `csharp_receiver`: the receiver step of a C# reference's name match.

use crate::csharp_receiver_guesses::csharp_receiver_guesses;
use resolve_csharp_visibility::is_csharp_built_in_receiver;
use resolve_receiver_words::split_method_ref;
use resolve_class_calls::typed_receiver_call;
use resolve_name_memo::ExactNameMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// The fork's `matchMethodCall` for a C# reference (name-matcher.ts:24374-25546). A name `split_method_ref` does not
/// split takes none. A dotted call (`receiver.method`, `Guard.Against.NullOrWhiteSpace`) takes the typed step
/// (`typed_receiver_call`, the fork's inference block :24560-24900), whose decided answer, an edge or none, ends the
/// step; else, as a `Class::method` call does, the guesses (`csharp_receiver_guesses`), told whether the receiver is
/// a local of a built-in type (`is_csharp_built_in_receiver`, :24833; never for `::`).
pub fn csharp_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if dotted {
        if let Some(answer) = typed_receiver_call(receiver, method, r, ctx, swift, None, None, imports) {
            return answer;
        }
    }
    let declared = dotted && is_csharp_built_in_receiver(receiver, r, ctx);
    csharp_receiver_guesses(receiver, method, declared, r, ctx, exact, swift, imports)
}
