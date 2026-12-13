//! `parse_check_definition`: the MCP definition of `parse_check` (Xiu's A3).

use ::source_files::PROJECT_CONFIG_FILENAME;
use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's A3 (server spec rule 37): a file's path and the text to check.
pub fn parse_check_definition() -> Value {
    json!({
        "name": "parse_check",
        "description": format!(
            "Checks whether the given text of a file parses with the grammar Ting indexes that file with, \
            its language picked as the indexer picks it, the extension mappings in the project's \
            {PROJECT_CONFIG_FILENAME} included. Answers whether it parses and, when it does not, each error with \
            its 1-based line and 0-based UTF-16 column. A file Ting has no tree to check for answers parses: false, \
            an empty errors list, and why in plain words under unsupported. Probes for an index only to find the \
            project root, reads the project's {PROJECT_CONFIG_FILENAME}, answers from no index and writes nothing \
            of its own."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": project_path_property(),
                "path": {
                    "type": "string",
                    "description": "The file's path relative to the project root, as the index stores it; picks its language as the indexer does"
                },
                "content": {
                    "type": "string",
                    "description": "The file's text to check"
                }
            },
            "required": ["path", "content"]
        },
        "annotations": read_only_annotations()
    })
}
