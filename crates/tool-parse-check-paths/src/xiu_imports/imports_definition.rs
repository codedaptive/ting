//! `imports_definition`: the MCP definition of `imports` (Xiu's C2).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's C2 (server spec rules 57 and 63): each import statement in one file, as written, with
/// the read-only annotations every built-in tool carries.
pub fn imports_definition() -> Value {
    json!({
        "name": "imports",
        "description": concat!(
            "Each import statement in one file, at any depth, in order: its first line, its whole text as ",
            "written, the names it imports and the path they come from, as written and not resolved. Rust (use ",
            "and extern crate): from is the path before the last segment or brace group (empty when none), names ",
            "each path below it with nested groups flattened; Python: from x import a, b as c gives from x and ",
            "names a and b as c, import a.b gives from null. A glob is *. A file changed since it was indexed is ",
            "caught up first; when that does not finish in time the answer is stale: true with the file's hash and ",
            "no imports. Rust and Python only; any other language answers unsupported in plain words."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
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
