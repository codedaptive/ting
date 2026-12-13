//! `is_dart_chain_link`: is a bare Dart call a later link of a call chain?

use crate::is_plain_dart_call::is_plain_dart_call;
use crate::is_receiver_less_dart_call::is_receiver_less_dart_call;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Whether a Dart call by a plain name is a later link of a call chain (fork `isDartChainLink`,
/// `name-matcher.ts:5365-5368`): `Provider.autoDispose.family(…)`, `events.map(f).transform(…)`,
/// `LoginState().withEmail(e).withPassword(p)`. The extractor records such a link by its bare name, its receiver
/// dropped; its line still shows the receiver's dot (`is_receiver_less_dart_call`). The file is read through `memo`.
pub fn is_dart_chain_link(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> bool {
    is_plain_dart_call(r) && !is_receiver_less_dart_call(r, ctx, memo)
}
