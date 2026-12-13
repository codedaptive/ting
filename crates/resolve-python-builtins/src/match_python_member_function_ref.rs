//! Resolving a Python `self.`/`cls.` member function reference to a member of the enclosing class.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

use resolve_call_syntax::is_python_property;
use crate::python_members::python_members;

/// Resolves a Python `self.name`/`cls.name` function reference (fork `matchMemberFunctionRef`, name-matcher.ts:296-354,
/// the `self`/`cls` branch). The name splits at its last `.`; only a receiver of exactly `self` or `cls` is handled,
/// so `self.a.b` and `obj.m` give `None`. The innermost class of the reference's file around its line owns it (no
/// class, `None`), and `python_members` of that class must give one same-family function or method that is neither
/// the referencing node nor a property; it resolves at 0.9 by `FunctionRef`. The fork's import branch (:308-329, a
/// receiver an import binds, resolved through `pythonRefClass`, the import resolver and `pythonGlobalMembers`) is not
/// ported.
pub fn match_python_member_function_ref(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let (receiver, member) = r.reference_name.rsplit_once('.')?;
    if receiver != "self" && receiver != "cls" {
        return None;
    }
    let owner = enclosing_class(r, ctx)?;
    let mut pool = python_members(&owner, member, ctx)
        .into_iter()
        .filter(|n| same_language_family(n.language, r.language));
    let target = pool.next()?;
    let taken = pool.next().is_none()
        && matches!(target.kind, NodeKind::Function | NodeKind::Method)
        && target.id != r.from_node_id
        && !is_python_property(target.language, target.kind, target.start_line, || ctx.read_lines(&target.file_path));
    taken.then(|| ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::FunctionRef))
}

/// The class in the reference's file spanning its line with the latest start line, the first such on a tie (fork
/// name-matcher.ts:349-351).
fn enclosing_class(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.start_line <= r.line && n.end_line >= r.line)
        .reduce(|best, n| if n.start_line > best.start_line { n } else { best })
}
