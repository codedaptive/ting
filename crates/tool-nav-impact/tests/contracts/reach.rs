use serde_json::{json, Value};
use shared::{EdgeKind, NodeKind};
use tool_nav_impact::impact::handle_impact;
use tool_support::handlers::focus::SESSION_FOCUS_ARG;
use graph_reader::contracts::rows::edge;
use project_fake::test_graph::{graph_project, symbol};

#[test]
fn marks_follow_uncertain_paths_until_a_certain_path_reaches_the_same_node() {
    let nodes = [
        symbol("r", NodeKind::Function, "target", "src/lib.rs", 1),
        symbol("a", NodeKind::Function, "possible", "lib/a.rs", 2),
        symbol("b", NodeKind::Function, "indirect", "lib/a.rs", 6),
        symbol("c", NodeKind::Function, "certain", "src/c.rs", 1),
        symbol("d", NodeKind::Function, "both", "src/d.rs", 1),
    ];
    let calls = |a, b| edge(a, b, EdgeKind::Calls, None);
    let mut guessed = calls("a", "r");
    guessed.metadata = json!({"resolvedBy":"exact-match","confidence":0.9})
        .as_object()
        .cloned();
    let mut low = calls("d", "r");
    low.metadata = json!({"confidence":0.5}).as_object().cloned();
    let repo = graph_project(
        "impact-paths",
        &nodes,
        &[guessed, low, calls("b", "a"), calls("c", "r"), calls("d", "c")],
    );
    let project = repo;
    let args = json!({"symbol":"target", "format":"json"});
    let answer = handle_impact(&project, args.as_object().unwrap(), None);
    let result: Value = serde_json::from_str(&answer.content[0].text).unwrap();
    let definition = &result["definitions"][0];
    assert_eq!(result["aggregation"], "definition");
    assert_eq!(definition["roots"], json!(["r"]));
    assert_eq!(result["nodeCount"], definition["nodeCount"]);
    assert_eq!(result["edgeCount"], definition["edgeCount"]);
    assert!(result["affected"][0].get("id").is_none());
    assert!(definition["affected"][0]["id"].is_string());
    assert!(result.get("edges").is_none());
    let edges = definition["edges"].as_array().unwrap();
    assert!(edges.iter().any(|e| e["nameOnly"] == true));
    assert!(edges.iter().any(|e| e["confidence"] == 0.5));
    for (name, uncertain) in [
        ("possible", true),
        ("indirect", true),
        ("both", false),
        ("certain", false),
    ] {
        for list in [&result["affected"], &definition["affected"]] {
            let item = list.as_array().unwrap().iter().find(|v| v["name"] == name).unwrap();
            assert_eq!(item["uncertainPath"], uncertain, "{item}");
        }
    }
    let args = json!({"symbol":"target", (SESSION_FOCUS_ARG):["src"]});
    let answer = handle_impact(&project, args.as_object().unwrap(), None);
    let text = &answer.content[0].text;
    let outside = text.split_once("## Outside focus (2)").unwrap().1;
    assert_eq!(outside.matches("**lib/a.rs:**").count(), 1);
    assert_eq!(outside.matches("[reached only through uncertain edges]").count(), 2);
}
