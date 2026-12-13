//! `dart_static_member`: the static member a Dart type itself declares.

use resolve_dart_scope::DART_TYPE_KINDS;
use crate::is_dart_getter::is_dart_setter;
use crate::is_dart_static_member::is_dart_static_member;
use crate::is_qualified_member::is_qualified_member;
use crate::nearest_to_call::nearest_to_call;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// The kinds a Dart static member is extracted as (fork `name-matcher.ts:5899`).
const STATIC_MEMBER_KINDS: [NodeKind; 4] = [NodeKind::Method, NodeKind::Function, NodeKind::Constant, NodeKind::EnumMember];

/// The static member `name` the Dart type `type_name` itself declares (fork `dartStaticMember`,
/// `name-matcher.ts:5889-5905`): a static method or getter, a named constructor or factory, a static constant, an
/// enum value (`is_dart_static_member`), declared in the file of a type of that name and qualified by it; never a
/// setter. Static members are not inherited, so no supertype is searched. `is_owner` narrows the types of that name
/// to the one meant (the one an import prefix brings in); `None` takes them all. Ties go to the call's own file, then
/// the nearest directory (`nearest_to_call`).
pub fn dart_static_member(
    type_name: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
    is_owner: Option<&dyn Fn(&Node) -> bool>,
) -> Option<Node> {
    let owners: Vec<Node> = ctx
        .get_nodes_by_name(type_name)
        .into_iter()
        .filter(|n| n.language == Language::Dart && DART_TYPE_KINDS.contains(&n.kind) && is_owner.is_none_or(|is| is(n)))
        .collect();
    if owners.is_empty() {
        return None;
    }
    let found = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|m| {
            m.language == Language::Dart
                && STATIC_MEMBER_KINDS.contains(&m.kind)
                && owners.iter().any(|o| o.file_path == m.file_path && is_qualified_member(&m.qualified_name, &o.qualified_name, name))
                && !is_dart_setter(m, ctx, memo)
                && is_dart_static_member(m, ctx, memo)
        })
        .collect();
    nearest_to_call(found, r)
}
