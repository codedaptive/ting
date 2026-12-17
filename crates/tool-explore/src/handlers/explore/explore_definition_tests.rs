// codechi:test rit
use super::*;
use ::tool_support::tokens_saved::TOKENS_SAVED_HELP;
#[test]
fn schema_matches_pinned_explore() {
    let d = explore_definition();
    assert_eq!(d["name"], "explore");
    assert_eq!(d["inputSchema"]["required"], serde_json::json!(["query"]));
    let p = d["inputSchema"]["properties"].as_object().unwrap();
    assert_eq!(
        p.keys().map(String::as_str).collect::<Vec<_>>(),
        ["query", "maxFiles", "scope", "projectPath"]
    );
    assert_eq!(p["maxFiles"]["type"], "number");
    assert_eq!(p["scope"]["enum"], serde_json::json!(["focus", "repo"]));
    assert!(!p.contains_key("_cgExploreSession"));
    assert!(!p.contains_key("fresh"));
    assert_eq!(d["_meta"]["anthropic/alwaysLoad"], true);
    assert_eq!(
        d["annotations"],
        ::tool_support::handlers::read_only_annotations()
    );
    assert!(d["description"]
        .as_str()
        .unwrap()
        .starts_with("PRIMARY TOOL — call FIRST"));
    assert!(d["description"]
        .as_str()
        .unwrap()
        .ends_with("Confidence ranks how an edge was bound; it is not a probability."));
    assert!(d["description"].as_str().unwrap().contains(TOKENS_SAVED_HELP));
}
