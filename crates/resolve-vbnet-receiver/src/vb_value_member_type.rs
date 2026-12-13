//! `vb_value_member_type`: the type a VB.NET field, property or function read as a value has.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

use crate::vb_resolve_type_parameter::vb_resolve_type_parameter;
use resolve_vbnet_binding::{vb_declared_return_type, vb_member_declared_type};
use resolve_vbnet_types::{VbType, vb_sited, vb_substitute};

/// The type a value member has, as written at it and sited at its start line: a method's return type, else the
/// field's or property's declared type (fork `valueMemberType`, vbnet-receivers.ts:1014-1024). A type parameter of its
/// class is what `args` gives it where it is reached from; when `args` gives it nothing, a type parameter means its
/// constraint (`vb_resolve_type_parameter`).
pub(crate) fn vb_value_member_type(
    member: &Node,
    ctx: &dyn ResolutionContext,
    args: &HashMap<String, VbType>,
) -> Option<VbType> {
    let declared = if member.kind == NodeKind::Method {
        vb_declared_return_type(member, ctx)
    } else {
        vb_member_declared_type(member, ctx)
    };
    let t = vb_sited(declared, &member.file_path, member.start_line);
    let given = t.as_ref().map(|t| vb_substitute(t, args));
    if given != t {
        return given;
    }
    vb_resolve_type_parameter(t, Some(member), ctx)
}
