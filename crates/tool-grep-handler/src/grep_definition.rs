use ::tool_support::handlers::focus::scope_property;
use ::tool_support::handlers::read_only_annotations;
use serde_json::{json, Value};

/// Port of grep-definition.ts `GREP_TOOL`, with the server's read-only annotations.
pub fn grep_definition() -> Value {
    json!({
        "name": "grep",
        "description": concat!(
            "Regex search over every file the Ting index has (only the session focus, when the session has one), with each hit grouped under its innermost enclosing ",
            "symbol (function, method, class) and the groups ranked by how many incoming calls, references, imports and ",
            "inheritance edges they have; a count marked `(N questionable)` includes N calls bound by name only, which ",
            "`strict: true` leaves out. Use it when you need EVERY occurrence of a string or name, not the top ",
            "matches. Hits outside any symbol are listed as module level. Capped at 300 hits; narrow with `in`. ",
            "In a session started with --focus it searches only inside the focus, unless scope: \"repo\"."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "maxLength": 4096,
                    "description": concat!(
                        "Regex (must be valid as both a JavaScript and a ripgrep regex), or a literal string with fixed: true. ",
                        "At most 4,096 characters; a longer pattern is refused with an error."
                    )
                },
                "in": {"type": "string", "description": "Repo-relative path prefix to search under, e.g. \"src/db\"."},
                "ignore_case": {"type": "boolean", "description": "Case-insensitive match."},
                "fixed": {"type": "boolean", "description": "Treat the pattern as a literal string, not a regex."},
                "strict": {"type": "boolean", "description": "Leave name-matched (questionable) incoming calls out of the in-edge counts and ranking."},
                "json": {"type": "boolean", "description": "Return the structured result as JSON instead of text."},
                "scope": scope_property(),
                "projectPath": {"type": "string", "description": "REQUIRED: the root path of the code to search (or any directory inside it); the index of the repository it is in is the one used. There is no default project."}
            },
            "required": ["pattern"]
        },
        "annotations": read_only_annotations()
    })
}
