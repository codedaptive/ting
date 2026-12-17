//! `cli_node`: the CLI's compact node.

use serde_json::{json, Map, Value};

use ::shared_model::Node;

/// `name`, `kind`, `filePath`, `startLine`: the CLI's compact node, keys in that order.
pub fn cli_node(node: &Node) -> Map<String, Value> {
    Map::from_iter([
        ("name".into(), json!(node.name)),
        ("kind".into(), json!(node.kind)),
        ("filePath".into(), json!(node.file_path)),
        ("startLine".into(), json!(node.start_line)),
    ])
}
