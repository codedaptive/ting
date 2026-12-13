//! `match_dart_member_read`: the getter a Dart member read (`x.area`) runs, or nothing.

use resolve_dart_scope::DART_TYPE_KINDS;
use crate::dart_member_of::dart_member_of;
use crate::is_dart_getter::is_dart_getter;
use resolve_base_text::is_plain_identifier;
use resolve_local_types::infer_local_receiver_type;
use resolve_member_types::infer_member_receiver_type;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, ReferenceKind};

/// A Dart member read's answer (fork `isDartMemberRead` and `matchDartMemberRead`, `name-matcher.ts:6361-6392`).
/// `None` when `r` is no member read: not a Dart `references` reference named `<receiver>.<member>`, each part a plain
/// identifier. Otherwise the step ends here (`Some`): a read runs code only when the member is a getter, so it links,
/// as a call, the getter `member` the receiver's type reaches (`dart_member_of`, getters only), or nothing: a field
/// read, a getter of a type outside the project, a receiver whose type is not written down. The type is the receiver
/// itself when it is capitalized and names a Dart type (`Config.instance`), else the receiver's declaration as a
/// parameter or local, else as a field of the class around the read. Never a same-named getter found by name alone.
pub fn match_dart_member_read(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Option<ResolvedRef>> {
    if r.language != Language::Dart || r.reference_kind != ReferenceKind::Edge(EdgeKind::References) {
        return None;
    }
    let (receiver, member) = r.reference_name.split_once('.')?;
    if !is_plain_identifier(receiver) || !is_plain_identifier(member) {
        return None;
    }
    Some(getter_read(receiver, member, r, ctx, memo))
}

/// The getter `receiver.member` runs, or `None`. Most reads are of fields, which mint no nodes, so the getter check
/// comes before the receiver's type is looked for.
fn getter_read(
    receiver: &str,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<ResolvedRef> {
    if !ctx.get_nodes_by_name(member).iter().any(|n| is_dart_getter(n, ctx, memo)) {
        return None;
    }
    let names_type = receiver.starts_with(|c: char| c.is_ascii_uppercase())
        && ctx
            .get_nodes_by_name(receiver)
            .iter()
            .any(|n| n.language == Language::Dart && DART_TYPE_KINDS.contains(&n.kind));
    let type_name = if names_type {
        receiver.to_string()
    } else {
        infer_local_receiver_type(receiver, r, ctx).or_else(|| infer_member_receiver_type(receiver, r, ctx))?
    };
    let (getter, _) = dart_member_of(&type_name, member, r, ctx, memo, &|n| is_dart_getter(n, ctx, memo), 0)?;
    Some(ResolvedRef {
        edge_kind: Some(EdgeKind::Calls),
        ..ResolvedRef::new(r, &getter.id, 0.9, ResolvedBy::InstanceMethod)
    })
}
