//! `match_rust_call`: Rust-exclusive decisions keep typed visibility separate from ordinary paths and self calls.

use resolve_rust_dispatch::rust_traits_method_call;
use resolve_rust_roots::rust_ref_offset;
use crate::match_rust_self_path::match_rust_self_path;
use crate::match_rust_as_mut_chain_call::match_rust_as_mut_chain_call;
use crate::match_rust_self_call::match_rust_self_call;
use crate::match_rust_self_field_call::match_rust_self_field_call;
use crate::match_rust_typed_receiver_call::match_rust_typed_receiver_call;
use crate::match_rust_written_receiver_call::match_rust_written_receiver_call;
use resolve_rust_members::rust_scoped_key;
use resolve_rust_types::rust_captures;
use resolve_rust_types::rust_generic_bounds;
use resolve_rust_type_lookup::RustCallResult;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

pub fn match_rust_call(r: &UnresolvedRef, cx: RustCx) -> RustCallResult {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return RustCallResult::NotApplicable;
    }
    let (result, typed) = decision(r, cx);
    if typed && matches!(&result, RustCallResult::Answer(Some(_))) {
        if let Ok(mut marked) = cx.memo.typed.lock() {
            marked.insert(rust_scoped_key(r));
        }
    }
    result
}

/// The Rust-exclusive answer for the call's written shape, and whether it was typed from a receiver or bound.
fn decision(r: &UnresolvedRef, cx: RustCx) -> (RustCallResult, bool) {
    if let Some(m) = rust_captures(r"^([\w.]+)\.(\w+)$", &r.reference_name) {
        return receiver_decision(&m[1], &m[2], r, cx);
    }
    if let Some(m) = rust_captures(r"^(\w+)::(\w+)$", &r.reference_name) {
        return owner_path_decision(&m[1], &m[2], r, cx);
    }
    // Any other path is the import step's (`via_rust_path`, the fork's `resolveRustPathReference`) or the shared
    // strategies': a factory chain (`Foo::new().bar`) the scoped-chain strategy, the rest qualified-name, exact-name
    // and fuzzy matching. The fork has no Rust-exclusive matcher for them.
    if r.reference_name.contains("::") {
        return (RustCallResult::NotApplicable, false);
    }
    match match_rust_as_mut_chain_call(r, cx) {
        RustCallResult::NotApplicable => (match_rust_written_receiver_call(r, cx), true),
        result => (result, false),
    }
}

/// `receiver.method`: a self call, a self field's call, or a call typed from the receiver's binding.
fn receiver_decision(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> (RustCallResult, bool) {
    match receiver {
        "self" => (
            RustCallResult::Answer(match_rust_self_call(method, r, cx)),
            false,
        ),
        _ if receiver.starts_with("self.") => (
            RustCallResult::Answer(match_rust_self_field_call(&receiver[5..], method, r, cx)),
            true,
        ),
        _ => (
            match_rust_typed_receiver_call(receiver, method, r, cx),
            true,
        ),
    }
}

/// `Owner::method`: `Self`'s own path, or a generic's bound traits. Any other owner, an outside trait's `use` alias
/// (`W::flush` under `use std::io::Write as W`) among them, is left to the fork's `matchMethodCall` receiver guesses
/// (name-matcher.ts:25211-25225, :25438-25540): the first argument picks no impl.
fn owner_path_decision(
    owner: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> (RustCallResult, bool) {
    if owner == "Self" {
        return (match_rust_self_path(method, r, cx), false);
    }
    let written = RustWrittenType {
        text: owner.to_string(),
        file: r.file_path.clone(),
        at: rust_ref_offset(r, cx),
        ..Default::default()
    };
    if let Some(bounds) = rust_generic_bounds(owner, &written, cx) {
        return (
            RustCallResult::Answer(
                rust_traits_method_call(&bounds, &written, method, r, cx).flatten(),
            ),
            true,
        );
    }
    (RustCallResult::NotApplicable, false)
}
