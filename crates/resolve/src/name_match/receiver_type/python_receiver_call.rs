use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

use super::infer_local_receiver_type;
use crate::name_match::method_call::{is_undeclared_type_name, typed_receiver_call};
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::python::builtins::is_python_built_in_dropped_call;
use crate::python::fixtures::python_fixture_return_type;
use crate::python::module_scope::{
    is_python_outside_module_receiver, python_global_receiver_target, python_declared_receiver_call,
    GlobalTarget,
};
use crate::swift::type_visibility::SwiftMemo;

static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+$").ok());

pub(crate) fn python_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    imports: &JsImportResolver,
) -> Option<Option<ResolvedRef>> {
    let word = WORD.as_ref().is_some_and(|re| re.is_match(receiver));
    if word {
        if let Some(decided) = python_declared_receiver_call(receiver, method, r, ctx) {
            return Some(decided);
        }
    }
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
    if !word {
        return None;
    }
    match python_global_receiver_target(receiver, method, r, ctx, true) {
        GlobalTarget::Node(target) => Some(Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::InstanceMethod))),
        GlobalTarget::NotGlobal | GlobalTarget::NoTarget => None,
    }
}
