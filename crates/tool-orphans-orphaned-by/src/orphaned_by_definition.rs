//! `orphaned_by_definition`: the MCP definition of `orphaned_by` (Xiu's B3).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's B3 (server spec rules 57 and 61): the symbols a set of symbols would leave unreached if
/// deleted, one step, with the read-only annotations every built-in tool carries.
pub fn orphaned_by_definition() -> Value {
    json!({
        "name": "orphaned_by",
        "description": concat!(
            "Which further symbols deleting a set of symbols would leave unreached: each orphaned symbol has a use ",
            "and every use lies inside the set, and it is not a test, an entry point, an implementation, or named or ",
            "mentioned anywhere outside the set. This is one step: add the orphaned symbols to the set and call ",
            "again, until the set stops growing. A name defined more than once answers its candidates; ask again ",
            "with the ids you want."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
                "symbols": {
                    "type": "array",
                    "items": {"type": "string"},
                    "minItems": 1,
                    "description": "The set: each a symbol id `<repo-relative path>::<qualified name>` from an earlier answer, or a bare or qualified name"
                },
                "format": {
                    "type": "string",
                    "enum": ["json"],
                    "default": "json",
                    "description": "The answer's form: json"
                }
            },
            "required": ["symbols"]
        },
        "annotations": read_only_annotations()
    })
}
