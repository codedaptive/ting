//! `vb_call_result_type`: the type of the value a VB.NET call gives.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

use crate::is_vb_me::is_vb_me;
use crate::vb_member_on::vb_member_on;
use crate::vb_receiver_type::vb_receiver_type;
use crate::vb_value_member_type::vb_value_member_type;
use crate::vb_member_found::VbMemberFound;
use crate::vb_receiver_type_answer::VbReceiverType;
use resolve_vbnet_lookup::vb_owners_of;
use resolve_vbnet_source::{vb_module_members_named, vb_types_around};
use resolve_vbnet_types::VbType;
use resolve_vbnet_kinds::VB_VALUE_KINDS;

/// The type of the value `member(…)` or `receiver.member(…)` gives at `r`, from the member's declaration
/// (`vb_value_member_type`; fork `callResultType`, vbnet-receivers.ts:1154-1177). With no receiver, or `Me`, `MyClass`
/// or `MyBase`, the member is a method or value of the innermost type around the call or one it inherits; with no
/// receiver, else a `Module`'s. Through a name, the member is on the types its declared type names
/// (`vb_receiver_type` one level deeper), or, nothing binding the name, on the type or module it names.
pub(crate) fn vb_call_result_type(
    receiver: Option<&str>,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    depth: u32,
) -> Option<VbType> {
    let found = match receiver {
        Some(name) if !is_vb_me(name) => through_name(name, member, r, ctx, depth),
        _ => {
            let owners: Vec<_> = vb_types_around(&r.file_path, r.line, ctx).into_iter().take(1).collect();
            let own = if owners.is_empty() { None } else { vb_member_on(&owners, member, r, ctx, true, None, None) };
            own.or_else(|| receiver.is_none().then(|| module_member(member, r, ctx)).flatten())
        }
    };
    found.and_then(|m| vb_value_member_type(&m.node, ctx, &m.args))
}

/// The member `name.member` calls: on the types `name`'s declared type names, else on the type or module `name` is.
fn through_name(
    name: &str,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    depth: u32,
) -> Option<VbMemberFound> {
    let t = vb_receiver_type(name, r, ctx, depth + 1);
    let owners = match &t {
        VbReceiverType::Unbound => {
            let written =
                VbType { name: name.to_string(), file: Some(r.file_path.clone()), line: Some(r.line), ..VbType::default() };
            vb_owners_of(&written, ctx)
        }
        VbReceiverType::Unknown => None,
        VbReceiverType::Typed(t) => vb_owners_of(t, ctx),
    }?;
    let typed = match &t {
        VbReceiverType::Typed(t) => Some(t),
        _ => None,
    };
    if owners.is_empty() {
        return None;
    }
    vb_member_on(&owners, member, r, ctx, true, typed, None)
}

/// The first method or value of a `Module` named `member`.
fn module_member(member: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbMemberFound> {
    let node = vb_module_members_named(member, r, ctx)
        .into_iter()
        .find(|n| n.kind == NodeKind::Method || VB_VALUE_KINDS.contains(&n.kind))?;
    Some(VbMemberFound { node, args: Default::default() })
}
