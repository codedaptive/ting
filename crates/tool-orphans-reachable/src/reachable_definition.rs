//! `reachable_definition`: the MCP definition of `reachable` (Xiu's B2).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's B2 (server spec rules 57 and 60): who reaches one symbol, by id or name, as JSON, with the
/// read-only annotations every built-in tool carries.
pub fn reachable_definition() -> Value {
    json!({
        "name": "reachable",
        "description": concat!(
            "Who reaches one symbol: each use the index counts, by the innermost symbol holding it (null at file ",
            "level), its file, line and kind (call, reference or test); whether the symbol is reached, also as an ",
            "entry point, an implementation or a constructor of a used type; and whether a caller may sit outside ",
            "this folder. Visibility alone is not reach. A name defined more than once answers its candidates; ask ",
            "again with the id you want."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
                "symbol": {
                    "type": "string",
                    "description": "A symbol id `<repo-relative path>::<qualified name>` from an earlier answer, or a bare or qualified name"
                },
                "format": {
                    "type": "string",
                    "enum": ["json"],
                    "default": "json",
                    "description": "The answer's form: json, the only one"
                }
            },
            "required": ["symbol"]
        },
        "annotations": read_only_annotations()
    })
}
