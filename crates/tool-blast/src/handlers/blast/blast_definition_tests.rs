// codechi:test zut
use super::blast_definition;
use serde_json::json;

#[test]
fn blast_definition_has_the_fork_schema_in_property_order() {
    let definition = blast_definition();
    assert_eq!(definition["name"], "blast");
    assert_eq!(definition["description"], concat!(
        "Blast radius of a diff: which symbols and files depend on the lines changed since a base git ref ",
        "(or, with no base, the uncommitted changes against HEAD, or the last commit when the tree is clean), ",
        "walked through the call/reference graph and grouped by directory. Use it to see what a branch or ",
        "working-tree change can affect before reviewing or testing it. Returns, per module, each ",
        "dependent with its file:line span, relation and depth; text lists up to 25 per module, and dependents in ",
        "test files are counted, not listed. json also lists every changed file and changed symbol. A dependent ",
        "reached only through name-matched calls or the type uses written with them ",
        "(the resolver matched the name, not a declared target) is marked ",
        "questionable; strict: true leaves those dependents out. In a session started with --focus it still ",
        "covers the whole repository and lists the dependents outside the focus under \"Outside focus (N)\" ",
        "(json: outsideFocus), after the ones inside it."
    ));
    let schema = &definition["inputSchema"];
    assert_eq!(schema["type"], "object");
    assert!(schema.get("required").is_none());
    let properties = schema["properties"].as_object().unwrap();
    assert_eq!(properties.keys().map(String::as_str).collect::<Vec<_>>(),
        ["projectPath", "base", "depth", "format", "strict"]);
    assert_eq!(properties["projectPath"], json!({"type":"string", "description":"REQUIRED: the root path of the code to query (or any directory inside it); the index of the repository it is in is the one used. There is no default project."}));
    assert_eq!(properties["base"], json!({"type":"string", "description":"Git ref to compare against, e.g. \"origin/main\" or a tag. Omit to use the uncommitted changes against HEAD, or the last commit when the tree is clean."}));
    assert_eq!(properties["depth"], json!({"type":["string", "integer"], "description":"How many dependent hops to walk: a positive integer as a string or number, or \"all\" (also \"full\" or \"max\") for the full closure. Default 2."}));
    assert_eq!(properties["format"], json!({"type":"string", "description":"Output format. Default text.", "enum":["text", "json", "markdown"]}));
    assert_eq!(properties["strict"], json!({"type":"boolean", "description":"Leave out dependents reached only through name-matched (questionable) calls or the type uses written with them instead of marking them. Default false."}));
    assert_eq!(definition["annotations"], json!({"readOnlyHint":true, "destructiveHint":false, "idempotentHint":true, "openWorldHint":false}));
}
