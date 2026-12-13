//! `resolve_swift_type_call`: resolve `TestHelpers.make()` on the project type it names, or not at all.

use std::collections::HashSet;

use resolve_swift_paths::Chain;
use resolve_swift_paths::declared_in;
use resolve_swift_paths::is_type_kind;
use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_base_model::context::ResolutionContext;
use resolve_rank::shared_dir_depth;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::Visibility;

/// `TestHelpers.make()` (`is_swift_type_call`) lands on the `make` the project type `TestHelpers` declares (fork
/// `resolveSwiftTypeCall`): its own, one an `extension TestHelpers` adds in any file, or one a project supertype or a
/// conformed protocol's extension supplies (`swift_supertype_chain`). A case (`Pred.literal(x)`) only as the type's own
/// member: Swift does not inherit cases. The receiver is the project's declaration of the name (`declaration_for`)
/// that the caller's file can see (`static_call_visible`).
///
/// - `None`: no project type of the name (`JSONDecoder.make()`), an alias, or another file's `private` type: the name
///   matcher takes the call.
/// - `Some(None)`: the receiver is a project type but the call lands nowhere: no visible declaration (another module's
///   type), no such member or two unrelated supertypes supplying it (an override chain gives the nearest override),
///   or a candidate the index holds under a method of the type (`Pred::render::literal`: a local function and a
///   misnested member cannot be told apart).
/// - `Some(Some(_))`: of the type's own overloads those of `decl`'s copy (`of_declaration`); of several left those the
///   call's labels fit (`fits_labels`, when any does), then `decl`'s body's, then the earliest by file and line.
pub fn resolve_swift_type_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
    fits_labels: &dyn Fn(&Node) -> Option<bool>,
) -> Option<Option<ResolvedRef>> {
    let t = SwiftTypes::new(ctx, memo);
    let (type_name, member) = r.reference_name.split_once('.')?;
    let project_types: Vec<Node> = ctx
        .get_nodes_by_name(type_name)
        .into_iter()
        .filter(|n| n.language == Language::Swift && is_type_kind(n.kind) && !t.is_extension(n))
        .collect();
    if project_types.is_empty() {
        return None;
    }
    let from = ctx.get_node_by_id(&r.from_node_id);
    let visible = |d: &Node| t.static_call_visible(d, &r.file_path);
    let Some(decl) = t.declaration_for(type_name, type_name, r, from.as_ref(), Some(&visible))
    else {
        return Some(None);
    };
    if decl.kind == NodeKind::TypeAlias
        || (decl.visibility == Some(Visibility::Private) && decl.file_path != r.file_path)
    {
        return None;
    }
    let path = t.type_path(&decl);
    let (mut own, mut inherited) = (Vec::new(), Vec::new());
    let mut chain: Option<Chain> = None;
    let mut candidates = ctx.get_nodes_by_name(member);
    candidates.extend(ctx.get_nodes_by_name(&format!("`{member}`")));
    for n in candidates {
        let kind_ok = matches!(
            n.kind,
            NodeKind::Method | NodeKind::Function | NodeKind::EnumMember
        );
        if n.language != Language::Swift || !kind_ok {
            continue;
        }
        let Some(owner) = t.member_type_path(&n) else {
            continue;
        };
        // Read past an enclosing method or function: a local function, or a misnested member. Declined.
        if Some(&owner) != t.owner_path(&n).as_ref() {
            continue;
        }
        if t.is_path(&owner, &path) {
            own.push(n);
            continue;
        }
        if n.kind == NodeKind::EnumMember {
            continue;
        }
        let chain = chain
            .get_or_insert_with(|| t.swift_supertype_chain(&t.type_nodes_at(&decl, &path), &path));
        if t.chain_key(&owner, chain).is_some() {
            inherited.push(n);
        }
    }
    let mut fit = if !own.is_empty() {
        t.of_declaration(own, &decl, &project_types, &path)
    } else {
        let fit = chain.map_or(Vec::new(), |c| t.nearest_overrides(inherited, &c));
        let owners: HashSet<Option<String>> = fit.iter().map(|n| t.member_type_path(n)).collect();
        if owners.len() > 1 {
            return Some(None);
        }
        let near = fit
            .iter()
            .map(|n| shared_dir_depth(&n.file_path, &decl.file_path))
            .max();
        fit.into_iter()
            .filter(|n| Some(shared_dir_depth(&n.file_path, &decl.file_path)) == near)
            .collect()
    };
    if fit.len() > 1 {
        let labelled: Vec<Node> = fit
            .iter()
            .filter(|n| fits_labels(n) == Some(true))
            .cloned()
            .collect();
        if !labelled.is_empty() {
            fit = labelled;
        }
        let in_body: Vec<Node> = fit
            .iter()
            .filter(|n| declared_in(n, &decl))
            .cloned()
            .collect();
        if !in_body.is_empty() {
            fit = in_body;
        }
    }
    let target = fit.into_iter().reduce(|a, b| {
        let a_first = a.file_path < b.file_path
            || (a.file_path == b.file_path && a.start_line <= b.start_line);
        if a_first {
            a
        } else {
            b
        }
    });
    Some(target.map(|t| ResolvedRef::new(r, &t.id, 0.9, ResolvedBy::QualifiedName)))
}
