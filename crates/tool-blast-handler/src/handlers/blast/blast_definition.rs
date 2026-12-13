use ::tool_support::handlers::read_only_annotations;
use serde_json::{json, Value};

/// Port of extension.ts `blastTool.definition`, with the read-only annotations the fork's registry sets on every
/// extension tool. One deliberate difference: the description says dependents are listed per module, up to 25 per
/// module, as the renderer lists them (fork render.ts `MAX_TEXT_SYMBOLS`); the fork's says per directory area.
pub fn blast_definition() -> Value {
    json!({
        "name": "blast",
        "description": concat!(
            "Blast radius of a diff: which symbols and files depend on the lines changed since a base git ref ",
            "(or, with no base, the uncommitted changes against HEAD, or the last commit when the tree is clean), ",
            "walked through the call/reference graph and grouped by directory. Use it to see what a branch or ",
            "working-tree change can affect before reviewing or testing it. Returns, per module, each ",
            "dependent with its file:line span, relation and depth; text lists up to 25 per module, and dependents in ",
            "test files are counted, not listed. json also lists every changed file and changed symbol. A dependent ",
            "reached only through name-matched calls (the resolver matched the name, not a declared target) is marked ",
            "questionable; strict: true leaves those dependents out. In a session started with --focus it still ",
            "covers the whole repository and lists the dependents outside the focus under \"Outside focus (N)\" ",
            "(json: outsideFocus), after the ones inside it."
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
                    "description": concat!(
                        "Git ref to compare against, e.g. \"origin/main\" or a tag. Omit to use the uncommitted ",
                        "changes against HEAD, or the last commit when the tree is clean."
                    )
                },
                "depth": {
                    "type": ["string", "integer"],
                    "description": concat!(
                        "How many dependent hops to walk: a positive integer as a string or number, or \"all\" ",
                        "(also \"full\" or \"max\") for the full closure. Default 2."
                    )
                },
                "format": {
                    "type": "string",
                    "description": "Output format. Default text.",
                    "enum": ["text", "json", "markdown"]
                },
                "strict": {
                    "type": "boolean",
                    "description": concat!(
                        "Leave out dependents reached only through name-matched (questionable) call edges ",
                        "instead of marking them. Default false."
                    )
                }
            }
        },
        "annotations": read_only_annotations()
    })
}
