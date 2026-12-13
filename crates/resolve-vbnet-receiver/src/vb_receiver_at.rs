//! `vb_receiver_at`: what the first link of a VB.NET receiver path is where a member is read through it.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::is_vb_me::is_vb_me;
use crate::vb_receiver_type::vb_receiver_type;
use crate::vb_resolve_type_parameter::vb_resolve_type_parameter;
use crate::vb_unescaped::vb_unescaped;
use crate::vb_value_receiver::vb_value_receiver;
use crate::vb_receiver::VbReceiver;
use crate::vb_receiver_type_answer::VbReceiverType;
use resolve_vbnet_lookup::{VB_READ_TYPE_KINDS, vb_supertypes_of, vb_types_named_at};
use resolve_vbnet_source::{vb_namespace_named, vb_types_around};
use resolve_vbnet_types::{VbType, read_vb_type, vb_sited};

/// What a receiver path's first link `head` is at `r` (fork `receiverAt`, vbnet-receivers.ts:1493-1525): `{T}` a value
/// of `T` (sited at the reference, a type parameter meaning its constraint); `Me` and `MyClass` the innermost type
/// around the read, `MyBase` the first supertype it inherits rather than implements; any other name as
/// `named_receiver` reads it. `None` where that is not known here.
pub(crate) fn vb_receiver_at(head: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbReceiver> {
    if head.starts_with('{') {
        let owner = ctx.get_node_by_id(&r.from_node_id);
        let written = vb_sited(read_vb_type(&head[1..head.len() - 1], 0), &r.file_path, r.line);
        return vb_value_receiver(vb_resolve_type_parameter(written, owner.as_ref(), ctx), ctx);
    }
    if is_vb_me(head) {
        let own = vb_types_around(&r.file_path, r.line, ctx).into_iter().next()?;
        if head.eq_ignore_ascii_case("MyBase") {
            return vb_value_receiver(vb_supertypes_of(&own, ctx).into_iter().find(|s| !s.implemented), ctx);
        }
        let typed = VbType { name: own.name.clone(), ..VbType::default() };
        return Some(VbReceiver { owners: vec![own], typed: Some(typed), ..VbReceiver::default() });
    }
    named_receiver(vb_unescaped(head), r, ctx)
}

/// A name holds a value of its declared type when something binds it (`vb_receiver_type`); unbound, or bound as a
/// value whose type has its name ("Color Color"), it means the project types of `VB_READ_TYPE_KINDS` it names there
/// (`None` when they are two); unbound and naming no type, the namespace it names.
fn named_receiver(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbReceiver> {
    let bound = vb_receiver_type(name, r, ctx, 0);
    let color_color = matches!(bound, VbReceiverType::Typed(_));
    let written = match bound {
        VbReceiverType::Unbound => {
            VbType { name: name.to_string(), file: Some(r.file_path.clone()), line: Some(r.line), ..VbType::default() }
        }
        VbReceiverType::Typed(t) if !t.array && t.name.to_lowercase() == name.to_lowercase() => t,
        VbReceiverType::Typed(t) => return vb_value_receiver(Some(t), ctx),
        VbReceiverType::Unknown => return None,
    };
    let found = vb_types_named_at(&written, ctx, &VB_READ_TYPE_KINDS);
    if found.ambiguous {
        return None;
    }
    if !found.owners.is_empty() {
        return Some(VbReceiver { owners: found.owners, through_type: true, color_color, ..VbReceiver::default() });
    }
    let namespace = if color_color { None } else { vb_namespace_named(name, r, ctx) }?;
    Some(VbReceiver { namespace: Some(namespace), ..VbReceiver::default() })
}
