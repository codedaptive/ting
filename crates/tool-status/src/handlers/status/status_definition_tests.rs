// codechi:test rit
use serde_json::json;

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

use super::status_definition::status_definition;

#[test]
fn is_the_forks_definition() {
    let expected = json!({
        "name": "status",
        "description": "Index health check: files, nodes, edges, last indexed time, and added/modified/removed counts. Skip unless debugging.",
        "inputSchema": {"type": "object", "properties": {"projectPath": project_path_property()}},
        "annotations": read_only_annotations(),
    });
    assert_eq!(status_definition().to_string(), expected.to_string());
}
