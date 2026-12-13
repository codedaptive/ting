//! `match_lua_receiver`: the receiver step of a Lua or Luau reference's name match.

use crate::split_lua_method_ref::split_lua_method_ref;
use resolve_qualified::match_class_method;
use resolve_method_guesses::receiver_name_guesses;
use resolve_class_calls::typed_receiver_call;
use resolve_name_memo::ExactNameMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// The Lua and Luau receiver step (the fork sends them through `matchMethodCall`, name-matcher.ts:32931-32932), with
/// the call split by `split_lua_method_ref`, so `ctx:Describe` is read as `fs.readFileSync` is: a dotted or colon
/// receiver typed by its declaration decides when it can (`typed_receiver_call`, a no-target included, :24504); else
/// `match_class_method`, then the receiver-name guesses (`receiver_name_guesses`).
pub fn match_lua_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let split = split_lua_method_ref(&r.reference_name);
    match split
        .filter(|(_, _, dotted)| *dotted)
        .and_then(|(receiver, method, _)| typed_receiver_call(receiver, method, r, ctx, swift, None, None, imports))
    {
        Some(answer) => answer,
        None => match_class_method(r, ctx).or_else(|| {
            let (receiver, method, dotted) = split?;
            receiver_name_guesses(receiver, method, dotted, r, ctx, exact, imports)
        }),
    }
}
