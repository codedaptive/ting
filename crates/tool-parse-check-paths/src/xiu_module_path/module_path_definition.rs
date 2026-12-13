//! `module_path_definition`: the MCP definition of `module_path` (Xiu's C1).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's C1 (server spec rules 57 and 62): how other files name one file's items, with the
/// read-only annotations every built-in tool carries. `language` is a plain string, not an enum, because a language
/// other than Rust or Python is answered unsupported in plain words rather than refused by the schema.
pub fn module_path_definition() -> Value {
    json!({
        "name": "module_path",
        "description": concat!(
            "How other files name one file's items. Rust: its module path from its crate root (crate::a::b; a ",
            "crate root is crate), the crate name other crates write for it (null when no other crate can name ",
            "it), and the parent file whose mod declaration makes it a module (null for a crate root). Python: its ",
            "dotted module name below the longest source root that holds it (pkg.mod). A path not yet on disk is ",
            "answered as the module it would be once created, with hash null; for Rust, parent names the file its ",
            "mod declaration goes in. A file with no module path answers module_path null and not_found in plain ",
            "words. A stale file is caught up first. A file Ting does not index answers not_indexed in plain ",
            "words. Rust and Python only; any other language answers unsupported in plain words."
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
