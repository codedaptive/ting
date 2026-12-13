//! `match_vb_typed_call`: a VB.NET `receiver.method()` call resolved through the receiver's declared type.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::EdgeKind;

use crate::vb_call_on_value::vb_call_on_value;
use resolve_vbnet_lookup::{vb_owners_of, vb_types_named_at};
use crate::read_through::read_through;
use resolve_vbnet_receiver::{VbReceiverType, vb_member_on, vb_receiver_type};
use resolve_vbnet_source::VB_TYPE_KINDS;
use resolve_vbnet_types::{VbType, vb_type_key};

/// Resolves `receiver.method()` through the receiver's declared type (fork `matchVbTypedCall`,
/// vbnet-receivers.ts:1347-1382). `None` (the fork's undefined: the name strategies go on) when `receiver` is not one
/// name (`^[A-Za-z_]\w*$`), its type is unknown or `Object` (a late-bound call), or nothing binds it and it names no
/// project type. `Some(None)` (no edge, never a guess) when the name or the type means two project types. A typed
/// receiver's call is what `vb_call_on_value` finds. An unbound receiver naming a type is a shared call on it: its
/// method at 0.85 by qualified name, else a field or property it indexes (`AppSession.Items(0)`), read through the
/// type (`read_through` at 0.85) as a `references` edge.
pub fn match_vb_typed_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    is_std_method: &dyn Fn(&str) -> bool,
) -> Option<Option<ResolvedRef>> {
    if !is_identifier(receiver) {
        return None;
    }
    match vb_receiver_type(receiver, r, ctx, 0) {
        VbReceiverType::Unbound => shared_call(receiver, method, r, ctx),
        VbReceiverType::Unknown => None,
        VbReceiverType::Typed(t) if vb_type_key(&t) == "object" => None,
        VbReceiverType::Typed(t) => {
            Some(vb_owners_of(&t, ctx).and_then(|owners| vb_call_on_value(&t, &owners, method, r, ctx, is_std_method)))
        }
    }
}

/// The fork's `/^[A-Za-z_]\w*$/`, `\w` being ASCII.
fn is_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A call on the project type or Module `receiver` names where the call is written (`M3U8.Download(…)`).
fn shared_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<ResolvedRef>> {
    let written =
        VbType { name: receiver.to_string(), file: Some(r.file_path.clone()), line: Some(r.line), ..VbType::default() };
    let named = vb_types_named_at(&written, ctx, &VB_TYPE_KINDS);
    if named.owners.is_empty() {
        return None;
    }
    if named.ambiguous {
        return Some(None);
    }
    if let Some(shared) = vb_member_on(&named.owners, method, r, ctx, false, None, None) {
        return Some(Some(ResolvedRef::new(r, &shared.node.id, 0.85, ResolvedBy::QualifiedName)));
    }
    let indexed = vb_member_on(&named.owners, method, r, ctx, true, None, None);
    Some(indexed.and_then(|found| read_through(&found.node, &named.owners, r, ctx, 0.85)).map(|mut read| {
        read.edge_kind = Some(EdgeKind::References);
        read
    }))
}
