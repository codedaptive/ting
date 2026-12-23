// codechi:test zut
use super::grep_definition::grep_definition;
use serde_json::json;

#[test]
fn grep_definition_is_the_fork_schema_in_property_order() {
    let definition = grep_definition();
    assert_eq!(definition["name"], "grep");
    assert_eq!(definition["description"], concat!(
        "Regex search over every file the Ting index has (only the session focus, when the session has one), with each hit grouped under its innermost enclosing ",
        "symbol (function, method, class) and the groups ranked by how many incoming calls, references, imports and ",
        "inheritance edges they have; a count marked `(N questionable)` includes N edges bound by name only, which ",
        "`strict: true` leaves out. Use it when you need EVERY occurrence of a string or name, not the top ",
        "matches. Hits outside any symbol are listed as module level. Capped at 300 hits; narrow with `in`. ",
        "In a session started with --focus it searches only inside the focus, unless scope: \"repo\"."
    ));
    let schema = &definition["inputSchema"];
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["required"], json!(["pattern"]));
    let properties = schema["properties"].as_object().unwrap();
    assert_eq!(
        properties.keys().map(String::as_str).collect::<Vec<_>>(),
        [
            "pattern",
            "in",
            "ignore_case",
            "fixed",
            "strict",
            "json",
            "scope",
            "projectPath"
        ]
    );
    assert_eq!(
        properties["pattern"],
        json!({"type":"string", "maxLength":4096, "description":"Regex (must be valid as both a JavaScript and a ripgrep regex), or a literal string with fixed: true. At most 4,096 characters; a longer pattern is refused with an error."})
    );
    assert_eq!(
        properties["in"],
        json!({"type":"string", "description":"Repo-relative path prefix to search under, e.g. \"src/db\"."})
    );
    assert_eq!(
        properties["ignore_case"],
        json!({"type":"boolean", "description":"Case-insensitive match."})
    );
    assert_eq!(
        properties["fixed"],
        json!({"type":"boolean", "description":"Treat the pattern as a literal string, not a regex."})
    );
    assert_eq!(
        properties["strict"],
        json!({"type":"boolean", "description":"Leave name-matched (questionable) incoming edges out of the in-edge counts and ranking."})
    );
    assert_eq!(
        properties["json"],
        json!({"type":"boolean", "description":"Return the structured result as JSON instead of text."})
    );
    assert_eq!(
        properties["scope"],
        json!({"type":"string", "enum":["focus", "repo"], "description":"Results stay inside the directories this session was started with (--focus). Pass \"repo\" to search the whole repository for this call. Has no effect when the session has no focus."})
    );
    assert_eq!(
        properties["projectPath"],
        json!({"type":"string", "description":"REQUIRED: the root path of the code to search (or any directory inside it); the index of the repository it is in is the one used. There is no default project."})
    );
    assert_eq!(
        definition["annotations"],
        json!({"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false})
    );
}
