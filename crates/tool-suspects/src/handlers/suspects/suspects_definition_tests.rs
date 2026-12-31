// codechi:test rit
use super::suspects_definition;
use serde_json::json;

#[test]
fn unit_b_definition_matches_fork_and_property_order() {
    let definition = suspects_definition();
    assert_eq!(definition, json!({
        "name": "suspects",
        "description": "Lists the call edges the resolver bound by name only or with low confidence, i.e. the calls most likely to point at the wrong definition, ranked by how suspicious they are. Each edge is flagged std-collision (Swift, Rust, Python, Dart, C#, VB.NET, Kotlin, Scala and Ruby: the name is a standard-library method, so a stdlib call may have been bound to a project method), missing-import (caller and target are in different modules and the caller does not import the target's), several-definitions (more than one definition of the name exists) or low-confidence. Returns ranked targets, each with its edge count, flags and up to maxEdgesPerTarget sample edges (caller, file, line). Use it to audit the call graph before trusting a flow through a common name. Confidence ranks how an edge was bound; it is not a probability.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {"type": "string", "description": "REQUIRED: the root path of the code to query (or any directory inside it); the report covers the project whose index that path belongs to. There is no default project: a call without it is answered \"missing argument: root path to the code you wish to query\"."},
                "limit": {"type": ["string", "integer"], "description": "How many targets to list: a positive integer as a string or number, or \"all\". Default 25."},
                "maxEdgesPerTarget": {"type": "number", "description": "Sample edges listed per target, a non-negative integer; 0 lists none but keeps each edge count. Default 5."},
                "format": {"type": "string", "description": "Output format: text, or json ({ version: 1, suspects }). Default text.", "enum": ["text", "json"]}
            }
        },
        "annotations": tool_support::handlers::read_only_annotations()
    }));
    assert_eq!(definition["inputSchema"]["properties"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["projectPath", "limit", "maxEdgesPerTarget", "format"]);
}
