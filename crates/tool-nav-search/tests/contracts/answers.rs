use serde_json::{json, Map, Value};

use ::tool_protocol::ToolResult;
use ::shared::NodeKind;
use ::project_fake::test_graph::graph_project;
use ::project_fake::test_graph::symbol;
use ::project_fake::FakeProject;

use tool_nav_search::search::handle_search;

fn call(project: &FakeProject, args: Value) -> ToolResult {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    handle_search(project, &map, None)
}

#[test]
fn rit_hits_are_listed_and_no_hit_has_the_forks_sentence() {
    let mut page = symbol("a", NodeKind::Function, "renderPage", "src/a.rs", 3);
    page.signature = Some("renderPage(view)".into());
    let nodes = [page];
    let project = graph_project("search-answer", &nodes, &[]);
    let found = call(&project, json!({"query": "renderPage"}));
    assert_eq!(
        found.content[0].text,
        "**Search Results (1 found)**\n\n**renderPage** (function)\nsrc/a.rs:3\n`renderPage(view)`\n\n\nIndex: no revision write 1"
    );
    let none = call(&project, json!({"query": "zzzqqq"}));
    assert_eq!(
        none.content[0].text,
        "No results found for \"zzzqqq\"\n\nIndex: no revision write 1"
    );
}

#[test]
fn a_missing_query_is_refused() {
    let project = graph_project("search-refused", &[], &[]);
    let refused = handle_search(&project, &Map::new(), None);
    assert!(refused.is_error);
    assert_eq!(refused.content[0].text, "Error: query must be a non-empty string");
}

use tool_support::handlers::focus::SESSION_FOCUS_ARG;

#[test]
fn focus_filters_before_the_cut_and_generated_files_move_only_after_it() {
    use tool_protocol::ProjectHandle;
    // The memory graph supplies tied hits in path order. Put the generated hit ahead of the hand-written one.
    let nodes = [
        symbol("best", NodeKind::Function, "leaf", "outside/best.rs", 1),
        symbol("generated", NodeKind::Function, "leaf", "src/rpc.pb.go", 1),
        symbol("inside", NodeKind::Function, "leaf_extra", "src/widget.rs", 2),
    ];
    let repo = graph_project("focused-generated", &nodes, &[]);
    let candidates = repo.search().search_nodes("leaf", &[], 3).unwrap();
    assert_eq!(candidates.iter().map(|hit| hit.node.id.as_str()).collect::<Vec<_>>(), ["best", "generated", "inside"]);
    let query = |limit, scope| {
        let args = json!({"query":"leaf", "limit":limit, "scope":scope, (SESSION_FOCUS_ARG):["src"]});
        call(&repo, args).content[0].text.clone()
    };
    let one = query(1, "focus");
    assert!(one.contains("src/rpc.pb.go") && !one.contains("src/widget.rs"), "{one}");
    let both = query(2, "focus");
    assert!(both.find("src/widget.rs").unwrap() < both.find("src/rpc.pb.go").unwrap());
    assert!(!both.contains("outside/best.rs"));
    assert!(query(3, "repo").contains("outside/best.rs"));
}

#[test]
fn rit_overfetch_is_fivefold_and_never_exceeds_five_hundred_candidates() {
    for (outside, limit, expected) in [(4, 1.0, 1), (5, 1.0, 0), (5, 1.5, 1), (500, 100.0, 0)] {
        let mut nodes: Vec<_> = (0..outside)
            .map(|i| {
                symbol(
                    &format!("out-{i}"),
                    NodeKind::Function,
                    "leaf",
                    &format!("outside/{i}.rs"),
                    1,
                )
            })
            .collect();
        nodes.push(symbol("inside", NodeKind::Function, "leaf_extra", "src/a.rs", 1));
        let project = graph_project("focused-fetch-bound", &nodes, &[]);
        let args = json!({"query":"leaf", "limit":limit, (SESSION_FOCUS_ARG):["src"]});
        let text = &call(&project, args).content[0].text;
        assert_eq!(text.contains("src/a.rs"), expected == 1, "{outside} {limit}: {text}");
        assert!(!text.contains("No results found"), "{text}");
    }
}
