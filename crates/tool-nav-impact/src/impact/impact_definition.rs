//! `impact_definition`: the MCP definition of `impact`.

use serde_json::{json, Value};

use ::tool_support::handlers::project_path_property::project_path_property;
use ::tool_support::handlers::read_only_annotations::read_only_annotations;

/// The fork's entry in its `tools` list: name, description (the fork's, plus that confidence ranks how an edge was
/// bound, not a probability: SPEC-codegraph-server rule 51), the input schema (`symbol`, `file`, `depth`, `format`,
/// `projectPath`, `symbol` required) and the read-only annotations. `format` (`text` or `json`, as orphans takes it)
/// is Tessera's own, for the JSON answer carrying the completeness object, the edge marks and `indexState`
/// (SPEC-codegraph-server rules 45, 49 and 53).
pub fn impact_definition() -> Value {
    json!({
        "name": "impact",
        "description": "List symbols affected by changing <symbol>. Use before a refactor. Confidence ranks how an edge was bound; it is not a probability.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "symbol": {
                    "type": "string",
                    "description": "Name of the symbol to analyze impact for",
                },
                "file": {
                    "type": "string",
                    "description": "Narrow to the definition in this file (path or suffix) when several same-named symbols exist",
                },
                "depth": {
                    "type": "number",
                    "description": "How many levels of dependencies to traverse (default: 2)",
                    "default": 2,
                },
                "format": {
                    "type": "string",
                    "description": "Output format. Default text.",
                    "enum": ["text", "json"],
                },
                "projectPath": project_path_property(),
            },
            "required": ["symbol"],
        },
        "annotations": read_only_annotations(),
    })
}
