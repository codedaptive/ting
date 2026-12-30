use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, ReferenceKind};

use super::infer_local_receiver_type;
use crate::name_match::method_call::{is_undeclared_type_name, typed_receiver_call};
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::python::builtins::is_python_built_in_dropped_call;
use crate::python::fixtures::python_fixture_return_type;
use crate::python::module_scope::{is_python_outside_module_receiver, python_global_receiver_target, GlobalTarget};
use crate::swift::type_visibility::SwiftMemo;

/// Fork `^\w+$` (name-matcher.ts:24653), `\w` ASCII as in JavaScript. Kept for parity: `split_method_ref` gives only
/// word characters and dots, and this receiver has no dot, so the test never fails here.
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_]+$").ok());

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
    let GlobalTarget::Node(target, mut writer_paths) = python_global_receiver_target(receiver, method, r, ctx, true)
    else {
        return None;
    };
    let mut found = ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::InstanceMethod);
    writer_paths.retain(|path| path != &r.file_path);
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && !writer_paths.is_empty() {
        found.metadata.get_or_insert_with(Default::default).insert("typeFrom".into(), writer_paths.into());
    }
    Some(Some(found))
}
