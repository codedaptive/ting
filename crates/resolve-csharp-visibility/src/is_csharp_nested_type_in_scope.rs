//! `is_csharp_nested_type_in_scope`: whether a bare C# name can reach a nested type.

use resolve_csharp_scope::csharp_ancestor_names;
use resolve_csharp_scope::is_csharp_type_kind;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Fork `isCsharpNestedTypeInScope` (`name-matcher.ts:8262-8276`): a type whose qualified name's owner (before the
/// last `::`) is a type declared in its file is reached by a bare name only from inside that owner (any partial part,
/// any depth: a type around `r` is the owner or nested in it) or from a type around `r` deriving from it
/// (`csharp_ancestor_names`). A type with no owner, or owned by a namespace, is not judged.
pub(crate) fn is_csharp_nested_type_in_scope(
    n: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    let Some((owner, _)) = n.qualified_name.rsplit_once("::") else {
        return true;
    };
    let declared = ctx.get_nodes_in_file(&n.file_path);
    let Some(owner_type) = declared.iter().find(|p| is_csharp_type_kind(p.kind) && p.qualified_name == owner) else {
        return true;
    };
    let enclosing: Vec<Node> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|p| is_csharp_type_kind(p.kind) && p.start_line <= r.line && p.end_line >= r.line)
        .collect();
    let inside = |p: &Node| {
        p.qualified_name == owner || p.qualified_name.strip_prefix(owner).is_some_and(|rest| rest.starts_with("::"))
    };
    enclosing.iter().any(inside)
        || enclosing.iter().any(|p| csharp_ancestor_names(&p.qualified_name, ctx, memo).contains(&owner_type.name))
}
