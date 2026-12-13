//! `orphans_definition`: the `orphans` tool's MCP definition.

use ::tool_support::handlers::read_only_annotations;
use serde_json::{json, Value};

/// The fork's `orphansTool.definition` (orphans/extension.ts), with the guessed section named as Tessera's report
/// names it, the closing confidence sentence added, and the read-only annotations.
pub fn orphans_definition() -> Value {
    json!({
        "name": "orphans",
        "description": concat!(
            "Symbols a branch adds with no callers found: the functions, methods and types added since the merge base of a base git ref ",
            "and HEAD with no incoming edge in the index, no unresolved reference by that name from the same ",
            "language, and (for an identifier name) no text match elsewhere in the indexed files (the report counts any ",
            "the search could not read). Interface/protocol/trait implementations and the ",
            "requirements of used ones, tests and code nested in them, program entry points (main, @main) and constructors ",
            "of used types are excluded and counted. Symbols whose only uses are name-only or low-confidence resolver ",
            "guesses, unresolved references by name, or text mentions (comments and strings included) are listed ",
            "separately as \"symbols with no callers found unless the guess is right\", with that evidence. Use it before review to find ",
            "code a change added with no callers found. Confidence ranks how an edge was bound; it is not a probability."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {
                    "type": "string",
                    "description": "REQUIRED: the root path of the code to query (or any directory inside it); the index of the repository it is in is the one used. There is no default project."
                },
                "base": {
                    "type": "string",
                    "description": "Git ref the branch is compared against, e.g. \"origin/main\" or a tag. Required."
                },
                "format": {
                    "type": "string",
                    "description": "Output format. Default text.",
                    "enum": ["text", "json"]
                }
            }
        },
        "annotations": read_only_annotations()
    })
}
