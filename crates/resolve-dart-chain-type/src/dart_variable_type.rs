//! `dart_variable_type`: the declared type of a Dart variable a chain starts from.

use resolve_dart_chain_text::dart_simple_type_name;
use resolve_dart_members::{dart_enclosing_type, dart_library_pick, dart_member_of, dart_return_type, is_dart_getter};
use crate::dart_constant_type::dart_constant_type;
use crate::dart_local_type::dart_local_type;
use resolve_member_types::infer_member_receiver_type;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// The declared type of the Dart variable `name` a chain at `r` starts from (fork `dartVariableType`,
/// `name-matcher.ts:5962-5972`), the first of: a local or parameter the function around the call declares
/// (`dart_local_type`; the nearest wins, and an untyped one ends the search with `None`), a field of the class around
/// it (`infer_member_receiver_type`), a getter of that class, or a top-level constant, the one the call's library
/// holds or the only one (`dart_library_pick`).
pub(crate) fn dart_variable_type(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    depth: u32,
) -> Option<String> {
    if let Some(local) = dart_local_type(name, r, ctx, memo, depth) {
        return local;
    }
    if let Some(field) = infer_member_receiver_type(name, r, ctx) {
        return dart_simple_type_name(&field);
    }
    let is_getter = |n: &Node| is_dart_getter(n, ctx, memo);
    let getter = dart_enclosing_type(r, ctx).and_then(|own| dart_member_of(&own.name, name, r, ctx, memo, &is_getter, 0));
    if let Some((getter, _)) = getter {
        return dart_return_type(&getter, &[], ctx, memo);
    }
    let tops: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.language == Language::Dart && n.kind == NodeKind::Constant && !n.qualified_name.contains("::"))
        .collect();
    let top = dart_library_pick(&tops, r, ctx, memo)?;
    dart_constant_type(&top, r, ctx, memo, depth)
}
