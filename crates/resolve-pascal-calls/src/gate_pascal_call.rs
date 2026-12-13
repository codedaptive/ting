//! `gate_pascal_call`: re-decide a Pascal call another strategy resolved to data or to a nested routine.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

use resolve_pascal_types::class_of_call;
use crate::declaration_in_scope::declaration_in_scope;
use resolve_pascal_routines::declared_in_routine;
use crate::is_bare_call::is_bare_call;
use resolve_pascal_outline::{PascalMemo, ScopeFound, is_data_kind, is_routine, pascal_named};
use crate::is_nested_routine::is_nested_routine;
use crate::is_procedural_data::is_procedural_data;

/// `found` for a Pascal `calls` reference, as the call's scope decides it (the fork's `gatePascalCall`,
/// pascal-scope.ts:190-197); any other reference's answer, and one whose target the context lacks, unchanged. A call
/// resolved to data runs only a routine the data holds (see `gate_data_call`); one resolved to a routine nested in
/// another comes only from inside that one (see `gate_nested_target`).
pub fn gate_pascal_call(
    found: Option<ResolvedRef>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let result = found?;
    if r.language != Language::Pascal || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return Some(result);
    }
    let Some(target) = ctx.get_node_by_id(&result.target_node_id) else {
        return Some(result);
    };
    if is_data_kind(target.kind) {
        return gate_data_call(&target, result, r, ctx, memo);
    }
    if is_nested_routine(&target, ctx, memo) {
        return gate_nested_target(result, r, ctx, memo);
    }
    Some(result)
}

/// A call resolved to data (pascal-scope.ts:199-212). Through a receiver, it stands when the data is Pascal and holds
/// a routine. A bare name the calling routine declares itself links nothing; else it is what its scope declares first
/// (see `to_declaration`). A name its scope declares nowhere (a `with` object's member) stands for the target when the
/// target holds a routine and no other Pascal node but an import has its name.
fn gate_data_call(
    target: &Node,
    result: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let holds = || target.language == Language::Pascal && is_procedural_data(target, ctx, memo);
    if !is_bare_call(r, ctx) {
        return holds().then_some(result);
    }
    let lower = r.reference_name.to_lowercase();
    if declared_in_routine(&lower, r, ctx, memo) {
        return None;
    }
    match declaration_in_scope(&lower, class_of_call(r, ctx, memo).as_ref(), r, ctx, memo) {
        Some(decl) => to_declaration(result, decl, ctx, memo),
        None => {
            let only = pascal_named(&lower, ctx, memo)
                .iter()
                .all(|n| n.id == target.id || n.kind == NodeKind::Import);
            (only && holds()).then_some(result)
        }
    }
}

/// A call resolved to a routine nested in another (pascal-scope.ts:470-478): a bare name is what its scope declares
/// first (see `to_declaration`); any other call, or a name its scope declares nowhere, links nothing.
fn gate_nested_target(
    result: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    if !is_bare_call(r, ctx) {
        return None;
    }
    let lower = r.reference_name.to_lowercase();
    let decl = declaration_in_scope(&lower, class_of_call(r, ctx, memo).as_ref(), r, ctx, memo)?;
    to_declaration(result, decl, ctx, memo)
}

/// `result` linked to `decl` with its strategy and confidence, when `decl` is a routine or data holding one; `None`
/// for any other declaration.
fn to_declaration(
    result: ResolvedRef,
    decl: ScopeFound,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ResolvedRef> {
    let runs = is_routine(&decl.node) || (is_data_kind(decl.node.kind) && is_procedural_data(&decl.node, ctx, memo));
    if !runs {
        return None;
    }
    if decl.node.id == result.target_node_id {
        return Some(result);
    }
    Some(ResolvedRef {
        target_node_id: decl.node.id,
        confidence: decl.confidence,
        resolved_by: decl.resolved_by,
        ..result
    })
}
