//! `vb_resolve_type_parameter`: what a VB.NET type means where it is written, a type parameter its constraint.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use resolve_vbnet_lookup::vb_type_parameters_of;
use resolve_vbnet_source::vb_types_around;
use resolve_vbnet_types::{VbType, is_vb_builtin};

/// What `t` means where it is written (fork `resolveTypeParameter`, vbnet-receivers.ts:1099-1112): a type parameter of
/// the method `owner` or of a type around `t`'s site (innermost first, the method first) stands for its constraint,
/// `None` when it has none; any other name stands for itself. An array, a built-in, a qualified name or a type with no
/// site is itself.
pub(crate) fn vb_resolve_type_parameter(
    t: Option<VbType>,
    owner: Option<&Node>,
    ctx: &dyn ResolutionContext,
) -> Option<VbType> {
    let t = t?;
    let file = match t.file.as_deref() {
        Some(file) if !file.is_empty() && !t.array && !is_vb_builtin(&t) && t.qualifier.is_none() => file,
        _ => return Some(t),
    };
    let key = t.name.to_lowercase();
    let method = owner.filter(|o| o.kind == NodeKind::Method).cloned();
    for decl in method.into_iter().chain(vb_types_around(file, t.line.unwrap_or(0), ctx)) {
        if let Some((_, constraint)) = vb_type_parameters_of(&decl, ctx).into_iter().find(|(p, _)| *p == key) {
            return constraint;
        }
    }
    Some(t)
}
