//! `VbMemberFound`: a VB.NET member found on a type, with what its type's parameters stand for.

use std::collections::HashMap;

use shared_model::Node;

use resolve_vbnet_types::VbType;

/// A member found on a type or one it inherits, and what the type parameters of the type declaring it stand for
/// where it is reached (the fork's `{ node, args }`, vbnet-receivers.ts:1026-1041, 1125-1152).
#[derive(Clone, Debug, PartialEq)]
pub struct VbMemberFound {
    pub node: Node,
    pub args: HashMap<String, VbType>,
}
