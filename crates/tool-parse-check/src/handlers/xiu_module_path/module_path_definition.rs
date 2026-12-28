//! `module_path_definition`: the MCP definition of `module_path` (Xiu's C1).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

pub fn module_path_definition() -> Value {
    json!({
        "name": "module_path",
        "description": concat!(
            "How other files name one file's items. Rust: its module path from its crate root (crate::a::b; a ",
            "crate root is crate), the crate name other crates write for it (null when no other crate can name ",
            "it), and the parent file whose mod declaration makes it a module (null for a crate root). Python: its ",
            "dotted module name below the longest source root that holds it (pkg.mod). A path that exists nowhere ",
            "yet is answered as the module it would be once created, with hash null; for Rust, parent names the ",
            "file its mod declaration goes in. A file with no module path answers module_path null and not_found in ",
            "plain words. A stale file is caught up first. A file Ting does not index answers not_indexed in plain ",
            "words. In a sparse folder with no layers below it, a path the sparse checkout leaves out answers ",
            "module_path null, hash null and not_indexed; with layers below, it is answered from the view. Rust and ",
            "Python only; any other language answers unsupported in plain words."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
                "file": {
                    "type": "string",
                    "description": "The repo-relative or absolute path of one file; it need not exist yet."
                },
                "language": {
                    "type": "string",
                    "description": "Ting's name for the file's language"
                }
            },
            "required": ["file", "language"]
        },
        "annotations": read_only_annotations()
    })
}
