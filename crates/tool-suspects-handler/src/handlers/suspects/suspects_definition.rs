use ::tool_support::handlers::read_only_annotations;
use serde_json::{json, Value};

/// Port of extension.ts `suspectsTool.definition`, with the read-only annotations the fork's registry sets on every
/// extension tool. The tool description is the fork's with the std-collision languages widened to every language
/// resolve's `is_std_method_name` covers, plus one help note, that confidence is not a probability (SPEC rule 51).
/// The defaults written into the descriptions are `MCP_DEFAULT_LIMIT` and `DEFAULT_MAX_EDGES`.
pub fn suspects_definition() -> Value {
    json!({
        "name": "suspects",
        "description": concat!(
            "Lists the call edges the resolver bound by name only or with low confidence, i.e. the calls most ",
            "likely to point at the wrong definition, ranked by how suspicious they are. Each edge is flagged ",
            "std-collision (Swift, Rust, Python, Dart, C#, VB.NET, Kotlin, Scala and Ruby: the name is a ",
            "standard-library method, so a stdlib call may have been bound to a project method), missing-import ",
            "(caller and target are in different modules and the caller ",
            "does not import the target's), several-definitions (more than one definition of the name exists) or ",
            "low-confidence. Returns ranked targets, each with its edge count, flags and up to maxEdgesPerTarget ",
            "sample edges (caller, file, line). Use it to audit the call graph before trusting a flow through ",
            "a common name.",
            " Confidence ranks how an edge was bound; it is not a probability."
        ),
        "inputSchema": {
            "type": "object",
            "properties": {
                "projectPath": {
                    "type": "string",
                    "description": concat!(
                        "REQUIRED: the root path of the code to query (or any directory inside it); the report ",
                        "covers the project whose index that path belongs to. There is no default project: a call ",
                        "without it is answered \"missing argument: root path to the code you wish to query\"."
                    )
                },
                "limit": {
                    "type": ["string", "integer"],
                    "description": concat!(
                        "How many targets to list: a positive integer as a string or number, or \"all\". ",
                        "Default 25."
                    )
                },
                "maxEdgesPerTarget": {
                    "type": "number",
                    "description": concat!(
                        "Sample edges listed per target, a non-negative integer; 0 lists none but keeps each edge ",
                        "count. Default 5."
                    )
                },
                "format": {
                    "type": "string",
                    "description": "Output format: text, or json ({ version: 1, suspects }). Default text.",
                    "enum": ["text", "json"]
                }
            }
        },
        "annotations": read_only_annotations()
    })
}
