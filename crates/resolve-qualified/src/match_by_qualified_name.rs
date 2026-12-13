//! `match_by_qualified_name`: resolve a `Scope::name` or `scope.name` reference by qualified name, or a Go name
//! written through a project import (bare names read from their line) by `match_go_qualified`.


use resolve_rank::ends_at_scope_boundary;
use resolve_rank::prefer_call_site_file;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;
use resolve_go_memo::GoMemo;
use crate::match_erlang_qualified::match_erlang_qualified;
use crate::match_go_qualified::match_go_qualified;

/// A `calls` reference never resolves to a yaml or properties config key that shares the written name
/// (`service.process()` against the key `service.process`, fork #1180).
fn keep_for_ref(n: &Node, r: &UnresolvedRef) -> bool {
    r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !(n.kind == NodeKind::Constant
            && matches!(n.language, Language::Yaml | Language::Properties))
}

/// A C# `using X.Y;` names a namespace (fork name-matcher.ts:15261-15269): the first of the project's namespace nodes
/// of that name, the call site's file first; with none, the file's own (external) using, never another file's using
/// of that name. The driver's `gate_imports_target` then drops the own using, so the reference stays unresolved.
/// Other references keep every candidate.
fn csharp_using_pool(candidates: Vec<Node>, r: &UnresolvedRef) -> Vec<Node> {
    if r.language != Language::Csharp || r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
        return candidates;
    }
    let (namespaces, rest): (Vec<Node>, Vec<Node>) =
        candidates.into_iter().partition(|n| n.kind == NodeKind::Namespace);
    if namespaces.is_empty() {
        return rest
            .into_iter()
            .filter(|n| n.kind != NodeKind::Import || n.file_path == r.file_path)
            .collect();
    }
    prefer_call_site_file(namespaces, &r.file_path).into_iter().take(1).collect()
}

fn resolved(r: &UnresolvedRef, node: &Node, confidence: f64) -> ResolvedRef {
    ResolvedRef::new(r, &node.id, confidence, ResolvedBy::QualifiedName)
}

/// A Go reference written through a project import is first bound to that package's exported member by
/// `match_go_qualified`, bare names read from their line included (the fork runs that import step ahead of every name
/// matcher, index.ts:2052-2055). Otherwise resolves a name containing `::` or `.` (fork `matchByQualifiedName`,
/// without the C/C++ rules). A C# `using` keeps only what `csharp_using_pool` leaves of the exact hits. An exact
/// qualified-name hit gets 0.95: the only one, or the call site's own file among several. A qualified Erlang name that missed it is answered by `match_erlang_qualified` alone (fork
/// name-matcher.ts:15296-15323). Otherwise nodes named like the last segment whose qualified name ends at a scope
/// boundary with the written name win with 0.85, those of the reference's own language family first and the call
/// site's own file first among them.
pub fn match_by_qualified_name(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<ResolvedRef> {
    if let Some(hit) = match_go_qualified(r, ctx, go) {
        return Some(hit);
    }
    let name = r.reference_name.as_str();
    if !name.contains("::") && !name.contains('.') {
        return None;
    }
    let exact = csharp_using_pool(
        ctx.get_nodes_by_qualified_name(name)
            .into_iter()
            .filter(|n| keep_for_ref(n, r))
            .collect(),
        r,
    );
    if let [only] = exact.as_slice() {
        return Some(resolved(r, only, 0.95));
    }
    if exact.len() > 1 {
        let ordered = prefer_call_site_file(exact, &r.file_path);
        if ordered[0].file_path == r.file_path {
            return Some(resolved(r, &ordered[0], 0.95));
        }
    }
    if r.language == Language::Erlang {
        if let Some((_, base)) = name.rsplit_once("::") {
            let named = ctx
                .shared_nodes_by_name(base)
                .iter()
                .filter(|n| keep_for_ref(n, r))
                .cloned()
                .collect();
            return match_erlang_qualified(r, named);
        }
    }
    let last = name.rsplit([':', '.']).next().filter(|s| !s.is_empty())?;
    let partial: Vec<Node> = ctx
        .shared_nodes_by_name(last)
        .iter()
        .filter(|n| keep_for_ref(n, r))
        .filter(|n| ends_at_scope_boundary(&n.qualified_name, name))
        .cloned()
        .collect();
    let own: Vec<Node> = partial
        .iter()
        .filter(|n| same_language_family(n.language, r.language))
        .cloned()
        .collect();
    let pool = if own.is_empty() { partial } else { own };
    let chosen = prefer_call_site_file(pool, &r.file_path)
        .into_iter()
        .next()?;
    Some(resolved(r, &chosen, 0.85))
}
