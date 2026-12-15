//! Definition attribution for a nonempty overload group.

use ::shared_model::Node;
use ::tool_nav_json::cli_json::definition_node;
use serde_json::{json, Map, Value};

/// The first overload supplies the heading; every overload contributes a root.
pub fn cli_definition(group: &[Node]) -> Map<String, Value> {
    Map::from_iter([
        ("definition".into(), Value::Object(definition_node(&group[0]))),
        (
            "roots".into(),
            json!(group.iter().map(|node| &node.id).collect::<Vec<_>>()),
        ),
    ])
}
