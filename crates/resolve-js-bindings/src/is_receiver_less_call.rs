//! `is_receiver_less_call`: whether a call is written with no receiver.

use resolve_name_memo::ExactNameMemo;
use crate::is_receiver_less_at::is_receiver_less_at;
use crate::ref_line::ref_line;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

/// Whether `r` is a `calls` reference written at its own name with no receiver (fork `isReceiverLessCall`,
/// `name-matcher.ts:4539-4564`): its line read through `memo`, then judged at `r`'s column by `is_receiver_less_at`.
/// False for another reference kind, a dotted name, or a line the file lacks.
pub fn is_receiver_less_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    let name = r.reference_name.as_str();
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) || name.contains('.') {
        return false;
    }
    ref_line(r, ctx, memo).is_some_and(|(line, at)| is_receiver_less_at(&line, at, name, r.language))
}
