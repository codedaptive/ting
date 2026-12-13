//! `match_vb_path_call`: a VB.NET `With` block's call through a receiver path, resolved through the path's type.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

use crate::vb_call_on_value::vb_call_on_value;
use resolve_vbnet_receiver::{vb_path_receiver, vb_unescaped};
use crate::vb_member_path::vb_member_path;

/// Resolves a call through a receiver path, which a `With` block sends for its `.Run()` (`With Me._h`, `With
/// DirectCast(o, T)`), as `match_vb_typed_call` resolves one through a typed name: what `vb_call_on_value` finds for
/// the path's value type and the method, unescaped (fork `matchVbPathCall`, vbnet-receivers.ts:1806-1823). `None`,
/// never a guess by the method's name, when the name is no member path, a link of the path is not typed here, or the
/// path names a type rather than a value.
pub fn match_vb_path_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    is_std_method: &dyn Fn(&str) -> bool,
) -> Option<ResolvedRef> {
    let path = vb_member_path(&r.reference_name)?;
    let at = vb_path_receiver(&path.head, &path.links, r, ctx)?;
    if at.through_type {
        return None;
    }
    vb_call_on_value(at.typed.as_ref()?, &at.owners, vb_unescaped(&path.member), r, ctx, is_std_method)
}
