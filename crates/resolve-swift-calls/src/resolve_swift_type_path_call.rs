//! `resolve_swift_type_path_call`: resolve `API.PackageController.GetRoute.query` on the type the path names.

use resolve_swift_paths::is_type_kind;
use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// What a type-path call can name: a method, or a case with associated values (`Gitlab.Error.requestFailed(status:)`).
fn is_path_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Function | NodeKind::EnumMember
    )
}

/// The candidates named `member` of the wanted kinds whose owner is `path` exactly, else those whose owner ends in it
/// or is it behind a module qualifier.
fn on_path(t: &SwiftTypes, member: &str, path: &str, kinds: fn(NodeKind) -> bool) -> Vec<Node> {
    let (mut exact, mut shortened) = (Vec::new(), Vec::new());
    for n in t.ctx.get_nodes_by_name(member) {
        if n.language != Language::Swift || !kinds(n.kind) {
            continue;
        }
        if is_type_kind(n.kind) && t.is_extension(&n) {
            continue;
        }
        let Some(owner) = t.owner_path(&n) else {
            continue;
        };
        if owner == path {
            exact.push(n);
        } else if owner.ends_with(&format!("::{path}")) || t.module_qualified(&owner, path) {
            shortened.push(n);
        }
    }
    if exact.is_empty() {
        shortened
    } else {
        exact
    }
}

/// A Swift call through a type path (`is_swift_type_path_call`) lands on the member of the type the path names (fork
/// `resolveSwiftTypePathCall`), never on the member's name alone: in a Vapor app every route's type has a `query`. A
/// capitalized member constructs the nested type of that name. A path the call's own namespace shortens
/// (`PackageController.GetRoute` inside `extension API`) or a module qualifier (`Vapor.HTTPStatus`) still fits. A
/// TCA `@Reducer enum Path`'s generated `Path.State.detail(…)` lands on the case written in `Path`. No type on the
/// path, or two, leaves the call unresolved; of one type's overloads the first declared wins.
pub fn resolve_swift_type_path_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Option<ResolvedRef> {
    let t = SwiftTypes::new(ctx, memo);
    let (receiver, member) = r.reference_name.rsplit_once('.')?;
    let path = receiver.split('.').collect::<Vec<_>>().join("::");
    let mut fit = if member.starts_with(|c: char| c.is_ascii_uppercase()) {
        on_path(&t, member, &path, is_type_kind)
    } else {
        Vec::new()
    };
    if fit.is_empty() {
        fit = on_path(&t, member, &path, is_path_member_kind);
    }
    if fit.is_empty() {
        let reducer = path
            .strip_suffix("::State")
            .or_else(|| path.strip_suffix("::Action"))
            .filter(|p| !p.is_empty());
        if let Some(reducer) = reducer {
            fit = ctx
                .get_nodes_by_name(member)
                .into_iter()
                .filter(|n| n.language == Language::Swift && n.kind == NodeKind::EnumMember)
                .filter(|n| {
                    t.owner_path(n)
                        .is_some_and(|o| o == reducer || o.ends_with(&format!("::{reducer}")))
                        && t.is_reducer_enum(n)
                })
                .collect();
        }
    }
    let first_owner = t.owner_path(fit.first()?);
    if fit.iter().any(|n| t.owner_path(n) != first_owner) {
        return None;
    }
    let target = fit.into_iter().reduce(|a, b| {
        let a_first = a.file_path < b.file_path
            || (a.file_path == b.file_path && a.start_line <= b.start_line);
        if a_first {
            a
        } else {
            b
        }
    })?;
    Some(ResolvedRef::new(
        r,
        &target.id,
        0.9,
        ResolvedBy::QualifiedName,
    ))
}
