//! `receiver_name_guesses`: a member call no typed receiver decided, guessed from the receiver's and method's names.

use crate::capitalized_receiver_strategy::capitalized_receiver_strategy;
use crate::class_receiver_strategy::class_receiver_strategy;
use crate::is_imported_module_receiver::is_imported_module_receiver;
use resolve_standard_methods::JS_BUILTIN_METHODS;
use resolve_receiver_words::keeps_type_receiver_open;
use crate::method_name_strategy::method_name_strategy;
use resolve_receiver_words::names_external_type;
use resolve_javascript::is_js_family;
use resolve_name_memo::ExactNameMemo;
use resolve_python_builtins::is_python_built_in_dropped_call;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The fork's `matchMethodCall` after its typed step (name-matcher.ts:25106-25546), in its order. A Python built-in
/// call the fork's driver drops before matching takes no guess (`is_python_built_in_dropped_call`, index.ts
/// :1774-1777, :3780-3818); the driver itself drops the JS family's built-in calls before any matching
/// (`is_js_built_in_or_external`). Then a receiver naming a class (`class_receiver_strategy`, :25106-25175). A
/// JS-family call (`calls`) stops with no edge when its method is a runtime one (`JS_BUILTIN_METHODS`) on a receiver
/// other than `this` or `super` (:25183-25189), or its receiver is a namespace import or an outside package's binding
/// (`is_imported_module_receiver`, :25191-25199). A receiver written as an outside type (`JSONDecoder.decode`,
/// `Uuid::new_v4`, `Foo.bar` with no `Foo` in the project) stops here unless a same-family node of that name passes
/// `keeps_type_receiver_open` (for Rust, C# and Java only the fork's type kinds do, so an enum member or function
/// named `Uuid` does not; :25211-25220); a Rust `module::function` path with a lowercase first segment
/// (`fs::remove_file`) stops too, since it names a function in a module, never a type's method (:25221-25225). Then a
/// receiver named after a class (`capitalized_receiver_strategy`, :25242-25294); then a guess by the method's name
/// (`method_name_strategy`, :25314-25542).
pub fn receiver_name_guesses(
    receiver: &str,
    method: &str,
    dotted: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    if is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    if let Some(found) = class_receiver_strategy(receiver, method, r, ctx, exact) {
        return Some(found);
    }
    if is_js_family(r.language)
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && ((!matches!(receiver, "this" | "super") && JS_BUILTIN_METHODS.contains(&method))
            || is_imported_module_receiver(receiver, r, ctx, imports))
    {
        return None;
    }
    if names_external_type(receiver, r.language)
        && !ctx.get_nodes_by_name(receiver).iter().any(|n| {
            same_language_family(n.language, r.language) && keeps_type_receiver_open(n.kind, r.language)
        })
    {
        return None;
    }
    if r.language == Language::Rust
        && !dotted
        && receiver.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
    {
        return None;
    }
    capitalized_receiver_strategy(receiver, method, r, ctx, exact)
        .or_else(|| method_name_strategy(receiver, method, r, ctx, exact, imports))
}
