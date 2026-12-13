//! `VbAncestor`: a type a VB.NET type inherits, with its type arguments there.

use std::collections::HashMap;

use shared_model::Node;

use resolve_vbnet_types::VbType;

/// A type a VB.NET type inherits, with what its type parameters (lowercased) stand for there: `T` -> `SiteSettings`
/// (fork `VbAncestor`, vbnet-receivers.ts:554-558).
#[derive(Clone, Debug)]
pub struct VbAncestor {
    pub node: Node,
    pub args: HashMap<String, VbType>,
}
