//! `references_definition`: the MCP definition of `references` (Xiu's B1).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's B1 (server spec rules 57 and 59): every place a symbol's own name is written, by id or
/// name, with the read-only annotations every built-in tool carries.
pub fn references_definition() -> Value {
    json!({
        "name": "references",
        "description": concat!(
            "Every place where one symbol's own name is written, so that replacing each span renames it: its ",
            "declaration (definition), the import statements that name it (import), every other edge into it ",
            "(use), and the names of tests that hold one of its places and are named after it (test-name). Each ",
            "place gives its file, 1-based line, 0-based UTF-16 col and end_col bounding the name, and verified: ",
            "false where the name could not be pinned down or its edge is a name-only guess. An alias's own uses ",
            "are not places; the import that binds it is. A name defined more than once answers its candidates; ",
            "ask again with the id you want. Files changed since they were indexed are caught up first; a file ",
            "still stale is listed stale: true and its places are left out. The answer says whether it may be ",
            "missing places, and why."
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
                    "description": "Output format. Default json.",
                    "enum": ["json"]
                }
            },
            "required": ["symbol"]
        },
        "annotations": read_only_annotations()
    })
}
