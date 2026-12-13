//! `typed_receiver_call`: a member call on a receiver whose declaration gives its type.

use resolve_receiver_words::is_method_owner_kind;
use resolve_method_owners::is_undeclared_type_name;
use crate::rust_shared_receiver_call::rust_shared_receiver_call;
use crate::ts_imported_type_file::ts_imported_type_file;
use crate::ts_outside_type_declaration::ts_outside_type_declaration;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use resolve_javascript::JS_BUILT_INS;
use resolve_method_on_type::resolve_method_on_pinned_type;
use resolve_method_on_type::resolve_method_on_ruby_type;
use resolve_local_types::infer_local_receiver_type;
use resolve_member_types::infer_member_receiver_type;
use resolve_member_types::is_member_typed_language;
use resolve_local_types::js_written_receiver_type;
use resolve_member_types::type_parameter_bound;
use resolve_ruby_scope::RubyMemo;
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// The fork's `TS_PRIMITIVE_TYPES` (js-builtins.ts:70-73): types only an annotation writes.
const TS_PRIMITIVE_TYPES: [&str; 12] = [
    "string", "number", "boolean", "bigint", "symbol", "void", "undefined", "null", "never", "unknown", "any",
    "object",
];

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

mod js_pin;
use js_pin::{js_pin};

/// A dotted call's receiver typed by its declaration, and the method looked up on that type (fork `matchMethodCall`'s
/// inference block): a local or parameter, else (member-typed languages) a field/property or its type-parameter bound.
/// Rust pairs the shared declaration with the binding line the exclusive reader could not type. `Some(answer)`
/// decides the call, including an outside type's no-target; `None` leaves the remaining shared strategies open.
/// In the JS family (TypeScript, JavaScript, TSX, JSX) a JS built-in or TS primitive type without the method is also
/// a no-target (fork :24868-24873); a type written with brackets (`Item[]`, `Element["ids"]`) is no evidence, since
/// the fork's array and indexed-property readings (:24736-24749) are not ported. A JS-family type is pinned to the
/// file `js_pin` names, whose class's method answers before a namesake's; a type imported from a declared outside
/// package that no project file declares is a no-target. Python reads locals only and takes the generic
/// path; the fork's Python checks reached when no local type is read, pytest fixtures (:24639), a receiver naming an
/// outside module (:24648) and a module-global instance (:24653), run in `python_receiver_call`, which calls this
/// only when the driver's built-in gate (`is_python_built_in_dropped_call`) drops nothing and a local type is read.
/// `ruby` is the resolver's Ruby memo, `Some` only from the Ruby receiver step: the method is then looked up by
/// `resolve_method_on_ruby_type`, which adds the class's real ancestry (a Ruby type is never pinned).
#[allow(clippy::too_many_arguments)]
pub fn typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    ruby: Option<&RubyMemo>,
    rust_binding_line: Option<usize>,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    if r.language == Language::Rust {
        return rust_shared_receiver_call(receiver, method, r, ctx, swift, rust_binding_line);
    }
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
    let Some(pinned) = (if js { js_pin(receiver, &type_name, r, ctx, imports) } else { Some(None) }) else {
        return Some(None);
    };
    let found = match ruby {
        Some(memo) => {
            resolve_method_on_ruby_type(&type_name, method, r, ctx, swift, memo, 0.9, ResolvedBy::InstanceMethod)
        }
        None => resolve_method_on_pinned_type(
            &type_name,
            method,
            r,
            ctx,
            swift,
            0.9,
            ResolvedBy::InstanceMethod,
            pinned.as_deref(),
        ),
    };
    if found.is_some() {
        return Some(found);
    }
    if js && (JS_BUILT_INS.contains(&type_name.as_str()) || TS_PRIMITIVE_TYPES.contains(&type_name.as_str())) {
        return Some(None);
    }
    let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
    is_undeclared_type_name(simple, r, ctx).then_some(None)
}
