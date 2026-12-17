//! `CONTAINER_KINDS`: the kinds `node` outlines.

use ::shared_model::NodeKind;

/// The fork's `CONTAINER_NODE_KINDS`: the kinds whose body is the sum of their members' bodies, for which
/// `node` with `includeCode` gives the outline rather than a wall of source.
pub const CONTAINER_KINDS: [NodeKind; 9] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Enum,
    NodeKind::Namespace,
    NodeKind::Module,
];
