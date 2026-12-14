use serde_json::{json, Value};
use shared::{EdgeKind, NodeKind};
use tool_nav_calls::callers::handle_callers;
use graph_reader::contracts::rows::edge;
use project_fake::test_graph::{graph_project, symbol};

#[test]
fn definitions_share_callers_but_keep_their_own_edges_and_limits() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "target", "src/b.rs", 1),
        symbol("one", NodeKind::Function, "first", "src/c.rs", 10),
        symbol("two", NodeKind::Function, "second", "src/d.rs", 20),
    ];
    let site = |caller, target, line| {
        let mut e = edge(caller, target, EdgeKind::Calls, None);
        e.line = Some(line);
        e
    };
    let repo = graph_project(
        "caller-union",
        &nodes,
        &[site("one", "a", 11), site("one", "b", 12), site("two", "b", 21)],
    );
    let query = |name, limit| {
        let args = json!({"symbol":name,"format":"json","limit":limit});
        let result = handle_callers(&repo, args.as_object().unwrap(), None);
        serde_json::from_str::<Value>(&result.content[0].text).unwrap()
    };
    let all = query("target", 20);
    assert_eq!(all["aggregation"], "union");
    assert_eq!(all["total"], 2);
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(
        keys(&all["targets"][0]),
        [
            "name",
            "kind",
            "filePath",
            "startLine",
            "id",
            "qualifiedName",
            "language"
        ]
    );
    assert_eq!(
        keys(&all["callers"][0]),
        [
            "name",
            "kind",
            "filePath",
            "startLine",
            "relationships",
            "lines",
            "recursive"
        ]
    );
    let first = all["callers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "first")
        .unwrap();
    assert_eq!(first["lines"], json!([11, 12]));
    assert_eq!(first["relationships"], json!(["calls"]));
    assert!(first.get("id").is_none());
    let cut = query("target", 1);
    assert_eq!(cut["truncated"], true);
    assert_eq!(cut["callers"].as_array().unwrap().len(), 1);
    assert_eq!(cut["definitions"].as_array().unwrap().len(), 2);
    for definition in cut["definitions"].as_array().unwrap() {
        assert_eq!(definition["edges"].as_array().unwrap().len(), 1);
        assert_eq!(definition["edges"][0]["source"], definition["callers"][0]["id"]);
        assert_eq!(definition["edges"][0]["provenance"], Value::Null);
    }
    let miss = query("zzzz_no_such_name", 20);
    assert_eq!(miss["targets"], json!([]));
    assert_eq!(miss["callers"], json!([]));
    assert!(miss["note"].as_str().unwrap().contains("found in the index"));
}

#[test]
fn callees_say_how_to_expand_a_cut_list_only_when_it_was_cut() {
    use tool_nav_calls::callees::handle_callees;
    let nodes = [
        symbol("entry", NodeKind::Function, "entry", "src/main.rs", 1),
        symbol("a", NodeKind::Function, "read_a", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "read_b", "src/b.rs", 1),
    ];
    let edges = [edge("entry", "a", EdgeKind::Calls, None), edge("entry", "b", EdgeKind::Calls, None)];
    let repo = graph_project("callees-limit", &nodes, &edges);
    for limit in [1, 2] {
        let args = json!({"symbol":"entry", "limit":limit});
        let response = handle_callees(&repo, args.as_object().unwrap(), None);
        let text = &response.content[0].text;
        let listed = ["read_a", "read_b"].iter().filter(|name| text.contains(**name)).count();
        assert_eq!(listed, limit, "{text}");
        if limit == 1 {
            let guidance = text
                .lines()
                .find(|line| line.contains("Showing 1 of 2 callees"))
                .unwrap();
            assert!(guidance.contains("pass") && guidance.contains("limit"), "{text}");
        }
        if limit == 2 {
            assert!(!text.contains("Showing "));
        }
    }
}
