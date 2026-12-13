//! `is_vb_member_read`: whether a reference is a VB.NET member read through a receiver.

use resolve_base_model::types::UnresolvedRef;
use shared_model::{EdgeKind, Language, ReferenceKind};

use crate::vb_member_path::vb_member_path;

/// Whether `r` is a VB.NET `references` read whose name is a member path (`vb_member_path`), which
/// `match_vb_member_read` alone resolves (fork `isVbMemberRead`, vbnet-receivers.ts:1447-1450).
pub fn is_vb_member_read(r: &UnresolvedRef) -> bool {
    r.language == Language::Vbnet
        && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        && vb_member_path(&r.reference_name).is_some()
}
