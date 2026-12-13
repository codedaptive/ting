use crate::match_dotted_call_chain::match_dotted_call_chain;
use crate::match_go_dotted_call_chain::match_go_dotted_call_chain;
use crate::match_scoped_call_chain;
use crate::TypeSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::Language;

/// Look up a method on the result of a constructor or factory call.
pub fn match_chain(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: TypeSearch<'_>,
    bare_match: &dyn Fn(&UnresolvedRef) -> Option<ResolvedRef>,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Rust => match_scoped_call_chain(r, ctx, search),
        // Fork name-matcher.ts:32891-32906, strategy 1d (its list also has C# and Dart, not routed here):
        // Objective-C's `[[X alloc] init]` is `X.alloc().init`; Java's `JavaFile.builder().build`, Kotlin's
        // `Session.open().close`, Pascal's `TFoo.Create().Run`; Go's `New().Method` has its own branch below.
        Language::Swift
        | Language::Objc
        | Language::Java
        | Language::Kotlin
        | Language::Scala
        | Language::Pascal => match_dotted_call_chain(r, ctx, search),
        Language::Go => match_go_dotted_call_chain(r, ctx, search, bare_match),
        _ => None,
    }
}
