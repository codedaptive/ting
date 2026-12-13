//! `ReferenceResolver::gate_go_target_kind`: a Go answer is a declaration of the kind the reference's position names.

use resolve_go_qualifiers::{go_dot_imported_supertype, is_go_bare_name, is_go_locally_bound, is_go_unknown_qualified};
use resolve_go_calls::go_type_position_target;
use resolve_go_packages::is_go_type_kind;
use resolve_go_memo::GoMemo;
use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::is_inheritance_ref;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

impl ReferenceResolver<'_> {
    /// The Go branches of the fork's `gateTargetKind` (`src/resolution/index.ts:4369-4449`), in its order:
    /// 1. A call or function value written bare that the function around it binds (a parameter, a `:=`, a `var`) is
    ///    that binding: dropped (index.ts:4375-4376).
    /// 2. A call through an expression (`h.Validate().Error()`) that found a type is dropped: a type is called only
    ///    bare (`T(x)`, `(*T)(x)`) or through its package (index.ts:4387-4388).
    /// 3. A `references` from a type declaration written through a qualifier that is none of the file's imports is
    ///    another package's namesake: dropped (index.ts:4423-4424).
    /// 4. An `instantiates`, or a `references` not from a route (whose handlers are values), is a type position:
    ///    `go_type_position_target` decides it (index.ts:4429-4431).
    /// 5. An `extends`/`implements` written through an unknown qualifier is dropped (index.ts:4446); a bare one
    ///    goes to `go_dot_imported_supertype` (index.ts:4449).
    ///
    /// Every other answer, and every answer for another language, passes unchanged.
    pub(crate) fn gate_go_target_kind(&self, found: Option<ResolvedRef>, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let found = found?;
        if r.language != Language::Go {
            return Some(found);
        }
        let (ctx, memo) = (self.ctx, &self.go);
        if is_bound_local_call(r, ctx, memo) || is_type_called_through_value(&found, r, ctx, memo) {
            return None;
        }
        let from = ctx.get_node_by_id(&r.from_node_id).map(|n| n.kind);
        let references = r.reference_kind == ReferenceKind::Edge(EdgeKind::References);
        if references && from.is_some_and(is_go_type_kind) && is_go_unknown_qualified(r, ctx, memo) {
            return None;
        }
        if r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates)
            || (references && from != Some(NodeKind::Route))
        {
            return go_type_position_target(found, r, ctx, memo);
        }
        if !is_inheritance_ref(r) {
            return Some(found);
        }
        if is_go_unknown_qualified(r, ctx, memo) {
            return None;
        }
        go_dot_imported_supertype(found, r, ctx, memo)
    }
}

/// Branch 1: a bare call or function value naming a parameter or local of the function around it.
fn is_bound_local_call(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls) | ReferenceKind::FunctionRef)
        && is_go_bare_name(r, ctx, memo)
        && is_go_locally_bound(r, ctx, memo)
}

/// Branch 2: an undotted call, not written bare, whose answer is a Go type.
fn is_type_called_through_value(found: &ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        && !r.reference_name.contains('.')
        && ctx.get_node_by_id(&found.target_node_id).is_some_and(|t| is_go_type_kind(t.kind))
        && !is_go_bare_name(r, ctx, memo)
}
