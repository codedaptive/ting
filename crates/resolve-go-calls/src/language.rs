//! Receiver and scope decisions for Go.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, Searches};
use shared_model::Language;
use resolve_go_memo::GoMemo;
use resolve_receiver_words::split_method_ref;
use crate::go_field_chain_call::go_field_chain_call;
/// Select the searches used by Go references.
pub struct GoResolver<'a> {
    pub go: &'a resolve_go_memo::GoMemo,
}

impl LanguageResolver for GoResolver<'_> {
    fn languages(&self) -> &[Language] {
        &[Language::Go]
    }

    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        crate::go_receiver::go_receiver(r, ctx, self.go, search)
    }

    fn priority(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        decide_go_chain_call(r, ctx, self.go)
    }
}

/// The decided answer for a Go name whose receiver, the part before its last `.`, holds a `.` of its own: the field
/// chain's (`go_field_chain_call`, fork name-matcher.ts:24939-24942) when the receiver is words and dots, else none
/// (`r.Context().Exec`: the fork's `dotMatch` rejects it, :24462-24469, and no node is named the whole dotted name).
/// `None`, leaving the reference open, for any other name.
fn decide_go_chain_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, go: &GoMemo) -> Option<Option<ResolvedRef>> {
    let (receiver, _) = r.reference_name.rsplit_once('.')?;
    if r.language != Language::Go || !receiver.contains('.') {
        return None;
    }
    Some(match split_method_ref(&r.reference_name) {
        Some((receiver, method, true)) => go_field_chain_call(receiver, method, r, ctx, go),
        _ => None,
    })
}
