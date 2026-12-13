//! `match_erlang_arity`: resolve a bare Erlang `f/N` reference to a function of exactly that arity.

use crate::erlang_imported_module::erlang_imported_module;
use resolve_rank::compute_path_proximity;
use resolve_rank::find_best_match;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

fn exact(r: &UnresolvedRef, node: &Node, confidence: f64) -> ResolvedRef {
    ResolvedRef::new(r, &node.id, confidence, ResolvedBy::ExactMatch)
}

fn is_header(path: &str) -> bool {
    path.ends_with(".hrl")
}

/// Resolves `name/arity` only to an Erlang function of that exact arity, never a sibling arity (fork
/// name-matcher.ts:32726-32775); every answer is an exact match. The candidates are the Erlang functions named `name`
/// whose qualified name ends with `/arity` (`/1` never matches `/11`). The first in the call site's own file wins at
/// 0.95 (a local call targets its own module). A function the file `-import`s comes from that module at 0.9, or
/// nothing when that module has none. Otherwise another module's function is reachable bare only through a header, so
/// a call outside a `.hrl` keeps only candidates in `.hrl` files. One left is 0.8; of several, the best match is 0.7
/// when its path proximity to the call site is at least 30 (two shared leading directories) and 0.4 otherwise.
pub fn match_erlang_arity(
    r: &UnresolvedRef,
    name: &str,
    arity: &str,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let tail = format!("/{arity}");
    let candidates: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            n.language == Language::Erlang
                && n.kind == NodeKind::Function
                && n.qualified_name.ends_with(&tail)
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    if let Some(local) = candidates.iter().find(|n| n.file_path == r.file_path) {
        return Some(exact(r, local, 0.95));
    }
    if let Some(module) = erlang_imported_module(name, arity, r, ctx) {
        let prefix = format!("{module}::");
        return candidates
            .iter()
            .find(|n| n.qualified_name.starts_with(&prefix))
            .map(|n| exact(r, n, 0.9));
    }
    let from_header = is_header(&r.file_path);
    let pool: Vec<&Node> = candidates
        .iter()
        .filter(|n| from_header || is_header(&n.file_path))
        .collect();
    match pool.as_slice() {
        [] => None,
        [only] => Some(exact(r, only, 0.8)),
        several => {
            let best = find_best_match(r, several)?;
            let near = compute_path_proximity(&r.file_path, &best.file_path) >= 30;
            Some(exact(r, best, if near { 0.7 } else { 0.4 }))
        }
    }
}
