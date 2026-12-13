//! `VbReceiverType`: what a VB.NET receiver name is declared as, if anything binds it.

use resolve_vbnet_types::VbType;

/// What `vb_receiver_type` finds for a receiver name (the fork's `VbType | null | undefined`, vbnet-receivers.ts:
/// 1185-1200): nothing binds it (a type or module name), it is bound with a type the source does not show, or it is
/// bound with a type.
#[derive(Clone, Debug, PartialEq)]
pub enum VbReceiverType {
    Unbound,
    Unknown,
    Typed(VbType),
}

impl From<Option<VbType>> for VbReceiverType {
    /// A bound name's type: `Unknown` when it is not known.
    fn from(t: Option<VbType>) -> Self {
        t.map_or(VbReceiverType::Unknown, VbReceiverType::Typed)
    }
}
