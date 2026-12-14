//! `symbol_definition`: the MCP definition of `symbol` (Xiu's A1).

use tool_support_arguments::read_only_annotations;
use serde_json::{json, Value};

/// The definition of Xiu's A1 (server spec rules 33-36): one symbol by id or name, with the read-only annotations
/// every built-in tool carries.
pub fn symbol_definition() -> Value {
    json!({
        "name": "symbol",
        "description": concat!(
            "One symbol's place: its id, kind, file and lines, the byte span of its text in the file as it is on ",
            "disk, the file's hash and the symbol's source. A name defined more than once answers its candidates, ",
            "each with its id and without source; ask again with the id you want. A file changed since it was ",
            "indexed is caught up first; when that does not finish in time the answer is stale: true with the ",
            "file's hash and no lines, byte span or source."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {
                    "type": "string",
                    "description": "REQUIRED: the root path of the code to query (or any directory inside it); the index of the repository it is in is the one used. There is no default project."
                },
                "symbol": {
                    "type": "string",
                    "description": "A symbol id `<repo-relative path>::<qualified name>` from an earlier answer, or a bare or qualified name"
                }
            },
            "required": ["symbol"]
        },
        "annotations": read_only_annotations()
    })
}
