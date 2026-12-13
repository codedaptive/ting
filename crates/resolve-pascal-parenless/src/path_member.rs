//! `PathMember`: what a dotted Pascal name's last link is declared as.

use shared_model::Node;

/// The declaration, and whether a unit's name qualified it (`Utils.Helper`) rather than a value's type (the fork's
/// `{node, unit}`, pascal-scope.ts:535).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PathMember {
    pub(crate) node: Node,
    pub(crate) unit: bool,
}
