//! `is_vb_outside_namesake`: whether a VB.NET member is declared as an outside type of its own name.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::vb_unescaped::vb_unescaped;
use crate::vb_value_member_type::vb_value_member_type;
use resolve_vbnet_lookup::{VB_READ_TYPE_KINDS, vb_types_named_at};
use resolve_vbnet_types::VbType;

/// Whether `member` is declared (`vb_value_member_type` with `args`) as a non-array type of its own unescaped name,
/// case aside, that names no project type of `VB_READ_TYPE_KINDS` there or names two of them (`Responser As
/// Responser`): a read through its name may be one through that type, which nothing here can tell (fork
/// `isOutsideNamesake`, vbnet-receivers.ts:1683-1704).
pub(crate) fn is_vb_outside_namesake(member: &Node, args: &HashMap<String, VbType>, ctx: &dyn ResolutionContext) -> bool {
    let Some(declared) = vb_value_member_type(member, ctx, args) else {
        return false;
    };
    if declared.array || declared.name.to_lowercase() != vb_unescaped(&member.name).to_lowercase() {
        return false;
    }
    let types = vb_types_named_at(&declared, ctx, &VB_READ_TYPE_KINDS);
    types.ambiguous || types.owners.is_empty()
}
