//! `retarget_swift_overload`: move a Swift call to the overload its argument labels fit.

use crate::paren_list_after::paren_list_after;
use crate::swift_argument_labels::swift_argument_labels;
use crate::swift_labels_fit::swift_labels_fit;
use resolve_go_memo::GoMemo;
use resolve_visibility::is_visible_across_files;
use resolve_swift_module::swift_module;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

/// The owner part of a qualified name (`Owner` for `Owner::name`; empty at the top level).
fn owner(n: &Node) -> &str {
    n.qualified_name.rsplit_once("::").map_or("", |(o, _)| o)
}

/// Whether a sibling in another file than `own` can be the call's overload: its file is in the SwiftPM module of the
/// reference's file or of `own`'s (a file outside the `Sources/<T>/`, `Tests/<T>/` layout has none, so it matches
/// nothing), and the reference can see it (`is_visible_across_files`: a Swift `private` or `fileprivate` member is
/// file-local). An `extension Cache` in another module extends that module's `Cache`, not this one. A module the
/// reference only imports is not admitted: an overload declared there is missed, never wrongly taken. `memo` is the
/// Go memo `is_visible_across_files` takes; Swift targets never read it, so one call's siblings share one.
fn reaches(
    sibling: &Node,
    own: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> bool {
    if sibling.file_path == own.file_path {
        return true;
    }
    let Some(module) = swift_module(&sibling.file_path) else {
        return false;
    };
    [&r.file_path, &own.file_path]
        .iter()
        .any(|p| swift_module(p).is_some_and(|m| m.id == module.id))
        && is_visible_across_files(sibling, r, ctx, memo)
}

/// A Swift call's answer moved to the overload its argument labels fit (the Swift branch of the fork's
/// `retargetSelfOverload`): Swift overloads by argument label as much as by count, so Alamofire's
/// `self.tableView(tableView, numberOfRowsInSection: section)` inside `tableView(_:titleForHeaderInSection:)` is the
/// other `tableView`. Its siblings are the Swift methods and functions of the same name and owner in its own file, and
/// in another file of the reference's or its own module that the reference can see (`reaches`), since an
/// `extension Outbox` in another file declares members of `Outbox` too. Only a method or function with such siblings
/// moves, only when its own parameter list does not fit the call's labels, and only to the one sibling whose list
/// does. When its own list or the call's cannot be read the answer stays, and a sibling whose parameter list cannot
/// be read is not counted.
pub fn retarget_swift_overload(
    found: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> ResolvedRef {
    if r.language != Language::Swift || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return found;
    }
    let Some(own) = ctx.get_node_by_id(&found.target_node_id) else {
        return found;
    };
    if !matches!(own.kind, NodeKind::Method | NodeKind::Function) {
        return found;
    }
    let memo = GoMemo::default();
    let siblings: Vec<Node> = ctx
        .shared_nodes_by_name(&own.name)
        .iter()
        .filter(|n| n.id != own.id && owner(n) == owner(&own) && n.language == Language::Swift)
        .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function))
        .filter(|n| reaches(n, &own, r, ctx, &memo))
        .cloned()
        .collect();
    let params = |n: &Node| paren_list_after(&n.file_path, n.start_line, 0, &own.name, ctx);
    if siblings.is_empty() || params(&own).is_none() {
        return found;
    }
    let Some(args) = paren_list_after(&r.file_path, r.line, r.column, &own.name, ctx) else {
        return found;
    };
    let labels = swift_argument_labels(&args);
    let fits = |n: &Node| params(n).map(|list| swift_labels_fit(&labels, &list));
    if fits(&own) != Some(false) {
        return found;
    }
    let fit: Vec<&Node> = siblings.iter().filter(|s| fits(s) == Some(true)).collect();
    match fit.as_slice() {
        [one] => ResolvedRef {
            target_node_id: one.id.clone(),
            ..found
        },
        _ => found,
    }
}
