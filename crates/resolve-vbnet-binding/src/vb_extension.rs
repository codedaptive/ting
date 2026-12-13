//! `VbExtension`: a VB.NET extension method and the type it extends.

use shared_model::Node;

use resolve_vbnet_types::VbType;

/// An extension method's declaration (fork `VbExtension`, vbnet-receivers.ts:1202-1206).
#[derive(Clone, Debug, PartialEq)]
pub struct VbExtension {
    pub node: Node,
    /// The type it extends; `None` when that is one of its own type parameters (it extends anything).
    pub param: Option<VbType>,
}
