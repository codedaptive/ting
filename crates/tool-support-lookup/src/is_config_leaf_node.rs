//! `is_config_leaf_node`: whether a node is one key of a configuration file.

use shared_model::{Node, NodeKind};

use crate::is_config_language::is_config_language;

/// The fork's `isConfigLeafNode` (fork #383): a `constant` in a configuration language (`is_config_language`).
/// Its line on disk is `key = <value>`, and the value is often a secret, so the tools show the key only.
pub fn is_config_leaf_node(node: &Node) -> bool {
    node.kind == NodeKind::Constant && is_config_language(node.language)
}
