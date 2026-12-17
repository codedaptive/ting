//! `match_dart_chain_link`: the member a later Dart chain link calls.

use resolve_dart_locals::dart_code_of;
use resolve_dart_chain_text::{dart_name_start, read_dart_chain};
use resolve_dart_members::{dart_member_of, dart_static_member, is_dart_setter};
use crate::dart_owner_of::dart_owner_of;
use crate::type_dart_chain::type_dart_chain;
use resolve_name_memo::ExactNameMemo;
use shared_text::is_js_whitespace as is_js_space;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node, NodeKind};

/// The confidence of a chain link's answer (fork `name-matcher.ts:5401-5402`, `:5405`): the member the receiver's
/// declared type reaches, below an exact or imported match, which name the target itself.
const CONFIDENCE: f64 = 0.85;

/// The member a later link of a Dart call chain (`X.autoDispose.family(…)`, `events.map(f).transform(…)`), which
/// arrives by its bare name, calls (fork `matchDartChainLink`, `name-matcher.ts:5382-5406`): the receiver before its
/// `.` or `?.` (never a cascade's `..`) is read back (`read_dart_chain`) and typed link by link (`type_dart_chain`).
/// On a type, the link is its static member, other than an enum value, `qualified-name`; on an instance, the member
/// other than a setter its lineage declares, `instance-method`. `None` when no Dart declaration carries the name, the
/// file or the receiver cannot be read, or the receiver's type is not established: never a member found by its name
/// alone.
pub fn match_dart_chain_link(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<ResolvedRef> {
    if !ctx.get_nodes_by_name(&r.reference_name).iter().any(|n| n.language == Language::Dart) {
        return None;
    }
    let code = dart_code_of(&r.file_path, ctx, memo)?;
    let start = dart_name_start(r, &code)?;
    let text = code.text.as_str();
    let dot = text[..start].trim_end_matches(is_js_space).len().checked_sub(1)?;
    if text.as_bytes()[dot] != b'.' || dot.checked_sub(1).is_some_and(|k| text.as_bytes()[k] == b'.') {
        return None;
    }
    let receiver_end = if dot > 0 && text.as_bytes()[dot - 1] == b'?' { dot - 1 } else { dot };
    let end = text[..receiver_end].trim_end_matches(is_js_space).len().checked_sub(1)?;
    let chain = read_dart_chain(text, end)?;
    let receiver = type_dart_chain(&chain, r, ctx, memo, 0)?;
    // Static members are the type's own: `p.Provider.autoDispose(…)` calls the constant, as
    // `Provider.autoDispose(…)` does.
    if receiver.is_static {
        let owner = dart_owner_of(&receiver);
        let member = dart_static_member(&receiver.type_name, &r.reference_name, r, ctx, memo, owner.as_deref())?;
        return (member.kind != NodeKind::EnumMember)
            .then(|| ResolvedRef::new(r, &member.id, CONFIDENCE, ResolvedBy::QualifiedName));
    }
    let not_setter = |n: &Node| !is_dart_setter(n, ctx, memo);
    let min_depth = u32::from(receiver.via_super);
    let (member, _) = dart_member_of(&receiver.type_name, &r.reference_name, r, ctx, memo, &not_setter, min_depth)?;
    Some(ResolvedRef::new(r, &member.id, CONFIDENCE, ResolvedBy::InstanceMethod))
}
