//! Receiver and scope decisions for Python.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_local_types::infer_local_receiver_type;
use resolve_type_memo::SwiftMemo;
use resolve_receiver_words::split_method_ref;
use crate::python_receiver_call::python_receiver_call;
/// Select the searches used by Python references.
pub struct PythonResolver<'a> {
    pub exact: &'a resolve_name_memo::ExactNameMemo,
    pub swift: &'a resolve_type_memo::SwiftMemo,
}

impl LanguageResolver for PythonResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Python]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        if r.reference_name.contains("().") {
            return crate::match_python_factory_chain(r, ctx);
        }
        if let Some(answer) = python_typed_receiver(r, ctx, self.swift, search) {
            return answer;
        }
        (search.class)().or_else(|| {
            if resolve_python_builtins::is_python_built_in_dropped_call(r, ctx) {
                return None;
            }
            let (owner, method, dotted) = split_method_ref(&r.reference_name)?;
            (search.guess)(owner, method, dotted)
        })
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, fuzzy: bool) -> NameRules<'a> {
        if fuzzy {
            return NameRules::default();
        }
        NameRules { admits: resolve_python_filter::python_exact_name_filter(r, ctx, self.exact), order: None }
    }
}


/// A Python dotted call's decided answer: from `python_receiver_call` for a receiver that is one name; for one with a
/// `.` of its own, none when the driver drops the call as built-in (`is_python_built_in_dropped_call`), else what
/// `match_python_attr_call` decides. `None` leaves the call open.
fn python_typed_receiver(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    search: &Searches<'_>,
) -> Option<Option<ResolvedRef>> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if !dotted {
        return None;
    }
    if !receiver.contains('.') {
        return python_receiver_call(receiver, method, r, ctx, swift, search);
    }
    if resolve_python_builtins::is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    crate::match_python_attr_call(receiver, method, r, ctx, &|head| {
        infer_local_receiver_type(head, r, ctx)
    })
}
