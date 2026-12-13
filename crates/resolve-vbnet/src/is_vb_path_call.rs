//! `is_vb_path_call`: whether a reference is a VB.NET call through a receiver path.

use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

use resolve_vbnet_receiver::is_vb_me;
use crate::vb_member_path::vb_member_path;

/// Whether `r` is a VB.NET `calls` reference through a receiver path, which only a `With` block sends (`.Run()` in
/// `With Me._h`, `With DirectCast(o, T)`): a member path with middle links, or through `{T}`, `Me`, `MyClass` or
/// `MyBase` (fork `isVbPathCall`, vbnet-receivers.ts:1452-1462). A call through a bare name (`x.Run`) is not one.
pub fn is_vb_path_call(r: &UnresolvedRef) -> bool {
    if r.language != Language::Vbnet || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return false;
    }
    vb_member_path(&r.reference_name)
        .is_some_and(|p| !p.links.is_empty() || p.head.starts_with('{') || is_vb_me(&p.head))
}
