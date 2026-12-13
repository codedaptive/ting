//! `swift_call_fits_labels`: does a `Type.member(…)` call's labelling fit a declaration?

use crate::paren_list_after::paren_list_after;
use crate::swift_argument_labels::swift_argument_labels;
use crate::swift_labels_fit::swift_labels_fit;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether a Swift `Type.member(…)` call's argument labels fit `decl`'s parameter list (fork `swiftCallFitsLabels`);
/// `None` when either list cannot be read: a call with no parenthesised arguments, or a member named with backticks.
pub fn swift_call_fits_labels(
    r: &UnresolvedRef,
    decl: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<bool> {
    let name = &r.reference_name;
    let member = &name[name.rfind('.').map_or(0, |d| d + 1)..];
    let args = paren_list_after(&r.file_path, r.line, r.column, member, ctx)?;
    let params = paren_list_after(&decl.file_path, decl.start_line, 0, &decl.name, ctx)?;
    Some(swift_labels_fit(&swift_argument_labels(&args), &params))
}
