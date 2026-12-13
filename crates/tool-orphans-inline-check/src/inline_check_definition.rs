//! `inline_check_definition`: the MCP definition of `inline_check` (Xiu's C3).

use ::tool_support::handlers::{project_path_property, read_only_annotations};
use serde_json::{json, Value};

/// The definition of Xiu's C3 (server spec rule 64): whether one function or method can be inlined, by id or name,
/// with the read-only annotations every built-in tool carries.
pub fn inline_check_definition() -> Value {
    json!({
        "name": "inline_check",
        "description": concat!(
            "Whether one function or method can be inlined. inlinable: true gives its body (the one expression it ",
            "returns, or its one expression statement, as written) and its params, each {name, text}. inlinable: ",
            "false gives the first reason that applies, in this order: defer, spawn, captures, multi-return, ",
            "side-effect-arg, not-single-statement. Either answer lists its call sites: the places where the name ",
            "is written in a call, each with side_effects: true when the call passes an argument with side effects ",
            "or its arguments cannot be read. Rust and Python only; any other language, or a symbol that is not a ",
            "function or method, answers unsupported in plain words. A name defined more than once answers its ",
            "candidates; ask again with the id you want. Files changed since they were indexed are caught up ",
            "first; a call site in a file still stale is left out, and a function whose own file is still stale ",
            "answers stale: true with its hash. The answer says whether it may be missing call sites, and why."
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
