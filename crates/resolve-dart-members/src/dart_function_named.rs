//! `dart_function_named`: the function a bare Dart call means.

use crate::dart_enclosing_type::dart_enclosing_type;
use crate::dart_library_pick::dart_library_pick;
use crate::dart_member_of::dart_member_of;
use crate::is_dart_getter::is_dart_getter;
use crate::is_dart_getter::is_dart_setter;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// The function a bare Dart call `name(…)` at `r` means (fork `dartFunctionNamed`, `name-matcher.ts:5923-5928`): a
/// member of the type around it, an implicit `this.` (`dart_member_of`, no getter or setter), else of the top-level
/// Dart functions of that name, the one the call's library holds or the only one (`dart_library_pick`).
pub fn dart_function_named(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Node> {
    let callable = |n: &Node| !is_dart_getter(n, ctx, memo) && !is_dart_setter(n, ctx, memo);
    let member = dart_enclosing_type(r, ctx).and_then(|own| dart_member_of(&own.name, name, r, ctx, memo, &callable, 0));
    if let Some((member, _)) = member {
        return Some(member);
    }
    let functions: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.language == Language::Dart && n.kind == NodeKind::Function && !n.qualified_name.contains("::"))
        .collect();
    dart_library_pick(&functions, r, ctx, memo)
}
