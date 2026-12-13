//! `this_member_fn_ref`: resolve a `this.<name>` function value to a member of the enclosing type.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

/// Kinds whose node is itself the scope a `this.` member lives in (fork `SUPERTYPE_BEARING_KINDS`, plus `module`).
fn is_scope_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Interface
            | NodeKind::Trait
            | NodeKind::Protocol
            | NodeKind::Enum
            | NodeKind::Module
    )
}

/// Resolves `this.<member>` to a function or method named `<scope>::<member>` in the reference's own file, never the
/// registering node itself; the earliest by position wins, at 0.95 (fork `resolveThisMemberFnRef`). The scope is the
/// from node when it is a type or module (a class-body hook), else its qualified name without the last segment; a
/// top-level from node has no scope and gives `None`. The from node is the scope as written: the fork's object-literal
/// owner walk (`thisScopeCaller`) rests on its JS source scan of literal blocks, which this port does not have, and a
/// Vue Options API member, the case this serves, is its own scope. A member found only on a supertype gives `None`:
/// the fork defers that case to a pass after every reference resolves, this port has no such pass, and an inline walk
/// would answer by batch boundary (a batch records no edge between its references).
pub fn this_member_fn_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let member = r.reference_name.strip_prefix("this.")?;
    if member.is_empty() {
        return None;
    }
    let from = ctx.get_node_by_id(&r.from_node_id)?;
    let prefix = if is_scope_kind(from.kind) {
        from.qualified_name.as_str()
    } else {
        match from.qualified_name.rfind("::") {
            Some(sep) if sep > 0 => &from.qualified_name[..sep],
            _ => return None,
        }
    };
    let target = ctx
        .get_nodes_by_qualified_name(&format!("{prefix}::{member}"))
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method))
        .filter(|n| n.file_path == r.file_path && n.id != r.from_node_id)
        .reduce(|a, b| if a.start_line <= b.start_line { a } else { b })?;
    Some(ResolvedRef::new(
        r,
        &target.id,
        0.95,
        ResolvedBy::FunctionRef,
    ))
}
