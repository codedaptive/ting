//! `definition_node`: a definition as the CLI heads it.

use serde_json::{json, Map, Value};

use ::shared_model::Node;

use super::cli_node;

/// `cli_node`, then `id`, `qualifiedName` and `language`: a definition as the CLI heads it.
pub fn definition_node(node: &Node) -> Map<String, Value> {
    let mut definition = cli_node(node);
    definition.insert("id".into(), json!(node.id));
    definition.insert("qualifiedName".into(), json!(node.qualified_name));
    definition.insert("language".into(), json!(node.language));
    definition
}
