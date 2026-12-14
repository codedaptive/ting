//! `symbols_in_definition`: the MCP definition of `symbols_in` (Xiu's A2).

use tool_support_arguments::read_only_annotations;
use serde_json::{json, Value};

/// The definition of Xiu's A2 (server spec rules 33-36): every symbol of one file, with the read-only annotations
/// every built-in tool carries.
pub fn symbols_in_definition() -> Value {
    json!({
        "name": "symbols_in",
        "description": concat!(
            "Every symbol of one file: each one's id, name, kind, lines and the byte span of its text in the file ",
            "as it is on disk, with the file's hash. A file changed since it was indexed is caught up first; when ",
            "that does not finish in time the answer is stale: true with the file's hash and no symbols. A file ",
            "Ting does not index says so in plain words."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {
                    "type": "string",
                    "description": "REQUIRED: the root path of the code to query (or any directory inside it); the index of the repository it is in is the one used. There is no default project."
                },
                "file": {
                    "type": "string",
                    "description": "The repo-relative or absolute path of one file."
                }
            },
            "required": ["file"]
        },
        "annotations": read_only_annotations()
    })
}
