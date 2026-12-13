//! `vb_member_at`: what a VB.NET name read through a receiver is as a receiver in turn.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::vb_member_on::vb_member_on;
use crate::vb_value_member_type::vb_value_member_type;
use crate::vb_value_receiver::vb_value_receiver;
use crate::vb_receiver::VbReceiver;
use crate::vb_instance_read_kinds::VB_INSTANCE_READ_KINDS;
use resolve_vbnet_lookup::{VB_READ_TYPE_KINDS, vb_module_member_in, vb_types_in_namespace};
use resolve_vbnet_source::vb_known_namespaces;

/// What `name`, read through `at`, is as a receiver in turn (fork `memberAt`, vbnet-receivers.ts:1527-1551). Through a
/// namespace, see `namespace_member`. Through a type or value, the member `name` (else `[name]`) of the owners
/// (`vb_member_on` with `at`'s type; a field, property, constant, variable or method, or through a type's name a type
/// nested in it): a nested type is read through its name, a value member holds a value of its type. `None` where the
/// member, or its type, is not known here.
pub(crate) fn vb_member_at(at: &VbReceiver, name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbReceiver> {
    if let Some(ns) = &at.namespace {
        return namespace_member(ns, name, r, ctx);
    }
    if at.owners.is_empty() {
        return None;
    }
    let fits = |n: &Node| {
        VB_INSTANCE_READ_KINDS.contains(&n.kind) || (at.through_type && VB_READ_TYPE_KINDS.contains(&n.kind))
    };
    let typed = at.typed.as_ref();
    let found = vb_member_on(&at.owners, name, r, ctx, true, typed, Some(&fits))
        .or_else(|| vb_member_on(&at.owners, &format!("[{name}]"), r, ctx, true, typed, Some(&fits)))?;
    if VB_READ_TYPE_KINDS.contains(&found.node.kind) {
        return Some(VbReceiver { owners: vec![found.node], through_type: true, ..VbReceiver::default() });
    }
    vb_value_receiver(vb_value_member_type(&found.node, ctx, &found.args), ctx)
}

/// Through namespace `ns`: the types named `name` declared in it (`None` when they are two), else the namespace nested
/// in it, else the value of its Modules' member `name`.
fn namespace_member(ns: &[String], name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbReceiver> {
    let types = vb_types_in_namespace(ns, name, r, ctx)?;
    if !types.is_empty() {
        return Some(VbReceiver { owners: types, through_type: true, ..VbReceiver::default() });
    }
    let mut nested = ns.to_vec();
    nested.push(name.to_lowercase());
    if vb_known_namespaces(ctx).contains(&nested.join(".")) {
        return Some(VbReceiver { namespace: Some(nested), ..VbReceiver::default() });
    }
    let member = vb_module_member_in(ns, name, r, ctx)?;
    vb_value_receiver(vb_value_member_type(&member, ctx, &HashMap::new()), ctx)
}
