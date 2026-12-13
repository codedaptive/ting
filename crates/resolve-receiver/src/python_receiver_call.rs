//! `python_receiver_call`: a Python member call on a receiver that is one name.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

use resolve_local_types::infer_local_receiver_type;
use resolve_method_owners::is_undeclared_type_name;
use resolve_class_calls::typed_receiver_call;
use resolve_method_on_type::resolve_method_on_type;
use resolve_python_builtins::is_python_built_in_dropped_call;
use resolve_python_fixtures::python_fixture_return_type;
use resolve_python_module_scope::is_python_outside_module_receiver;
use resolve_python_globals::{GlobalTarget, python_global_receiver_target};
use resolve_swift_paths::SwiftMemo;

/// Fork `^\w+$` (name-matcher.ts:24653), `\w` ASCII as in JavaScript. Kept for parity: `split_method_ref` gives only
/// word characters and dots, and this receiver has no dot, so the test never fails here.
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+$").ok());

/// `receiver.method` at `r` for a Python receiver with no `.` of its own, in the fork's order. First the driver's
/// built-in filter (`is_python_built_in_dropped_call`, index.ts:1774-1777): the fork drops such a call whole, and its
/// one way back (`matchPythonTypedLocalCall`, name-matcher.ts:28892) is not ported, so a dropped call is left open
/// here and goes on to the remaining strategies, without any of the steps below. Then (`matchMethodCall`,
/// name-matcher.ts:24588-24656): a local or parameter type read in the calling function (:24588-24591) decides
/// through `typed_receiver_call`; else the class the pytest fixture of that name returns
/// (`python_fixture_return_type`, :24639) gives its method at 0.9 by instance method, or no edge when no project class
/// has that name (`is_undeclared_type_name`, :24896); else a receiver naming a module imported from outside the
/// project (`is_python_outside_module_receiver`, :24648) gives no edge; else a word receiver that is the file's
/// module-level instance (`python_global_receiver_target` with `call` true, :24653-24656) gives its target at 0.9 by
/// instance method, an edge only when that target is one node.
/// `Some(None)` decides no edge; `None` leaves the call open, as a receiver that is no module global of the file, or a
/// global with no target, does.
pub(crate) fn python_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    if is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    if infer_local_receiver_type(receiver, r, ctx).is_some() {
        return typed_receiver_call(receiver, method, r, ctx, swift, None, None, imports);
    }
    if let Some(type_name) = python_fixture_return_type(receiver, r, ctx) {
        if let Some(found) =
            resolve_method_on_type(&type_name, method, r, ctx, swift, 0.9, ResolvedBy::InstanceMethod)
        {
            return Some(Some(found));
        }
        let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
        return is_undeclared_type_name(simple, r, ctx).then_some(None);
    }
    if is_python_outside_module_receiver(receiver, r, ctx) {
        return Some(None);
    }
    if !WORD.as_ref()?.is_match(receiver) {
        return None;
    }
    match python_global_receiver_target(receiver, method, r, ctx, true) {
        GlobalTarget::Node(target) => Some(Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::InstanceMethod))),
        GlobalTarget::NotGlobal | GlobalTarget::NoTarget => None,
    }
}
