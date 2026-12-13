//! `vb_receiver_type`: what a VB.NET receiver name is declared as where a call or read is.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::vb_call_result_type::vb_call_result_type;
use crate::vb_member_around::vb_member_around;
use crate::vb_resolve_type_parameter::vb_resolve_type_parameter;
use crate::vb_value_member_type::vb_value_member_type;
use crate::vb_receiver_type_answer::VbReceiverType;
use resolve_vbnet_binding::vb_local_binding;
use resolve_vbnet_types::{VbBinding, vb_element_type, vb_sited};

/// What a receiver named `name` is declared as at `r` (fork `receiverType` and `memberType`, vbnet-receivers.ts:
/// 1043-1051, 1185-1200). Past depth 2, `Unknown`. A local or parameter binding (`vb_local_binding`) gives its written
/// type sited at the binding's line (a type parameter of the reference's member or a type around it meaning its
/// constraint), the result type of the call it holds, or the element type of the collection a `For Each` walks, each
/// read at the binding's line; any other binding is `Unknown`. With no binding, the member the name reads there
/// (`vb_member_around`) gives its value type, `Unbound` when there is none.
pub fn vb_receiver_type(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext, depth: u32) -> VbReceiverType {
    if depth > 2 {
        return VbReceiverType::Unknown;
    }
    let Some((binding, line)) = vb_local_binding(name, r, ctx) else {
        return match vb_member_around(name, r, ctx) {
            Some(member) => vb_value_member_type(&member.node, ctx, &member.args).into(),
            None => VbReceiverType::Unbound,
        };
    };
    let at = UnresolvedRef { line, ..r.clone() };
    match binding {
        VbBinding::Type(t) => {
            let owner = ctx.get_node_by_id(&r.from_node_id);
            vb_resolve_type_parameter(vb_sited(Some(t), &r.file_path, line), owner.as_ref(), ctx).into()
        }
        VbBinding::Call { receiver, member } => {
            vb_call_result_type(receiver.as_deref(), &member, &at, ctx, depth).into()
        }
        VbBinding::Each { collection } => match vb_receiver_type(&collection, &at, ctx, depth + 1) {
            VbReceiverType::Typed(c) => vb_element_type(&c).into(),
            _ => VbReceiverType::Unknown,
        },
        VbBinding::Unknown => VbReceiverType::Unknown,
    }
}
