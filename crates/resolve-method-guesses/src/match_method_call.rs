//! `match_method_call`: a member call resolved through its receiver.

use crate::receiver_name_guesses::receiver_name_guesses;
use resolve_receiver_words::split_method_ref;
use resolve_class_calls::typed_receiver_call;
use resolve_name_memo::ExactNameMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// A `receiver.method` or `Class::method` call (fork `matchMethodCall`), in the fork's order: a dotted receiver typed
/// by its declaration (`typed_receiver_call`) decides when it can, a no-target included; otherwise the guesses from the
/// receiver's and method's names (`receiver_name_guesses`: a class receiver, the outside-type and Rust module-path
/// gates, a receiver named after a class, then a guess by the method's name).
///
/// Rust-exclusive self, typed-receiver and path decisions run before this strategy; an unread binding's line is
/// retained for the shared inference. The caller routes Swift, Rust and Pascal here. TypeScript, JavaScript, TSX, JSX
/// and Python take `typed_receiver_call` and their own typed steps in `match_receiver`, Objective-C its
/// `objc_receiver_call`, Go its `go_typed_receiver_call`, each then `match_class_method`, then the same
/// `receiver_name_guesses` (a Go chain receiver takes `match_class_method` alone).
pub fn match_method_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if dotted {
        if let Some(decided) =
            typed_receiver_call(receiver, method, r, ctx, swift, None, rust_binding_line, imports)
        {
            return decided;
        }
    }
    receiver_name_guesses(receiver, method, dotted, r, ctx, exact, imports)
}
