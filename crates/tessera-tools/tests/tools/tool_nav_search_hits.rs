use search_api::SearchRead;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::TestProject;

use ::tool_nav::handlers::search::search_hits;

fn project(label: &str) -> TestProject {
    let nodes = [
        symbol("g", NodeKind::Function, "Send", "api/rpc.pb.go", 7),
        symbol("k", NodeKind::Method, "Send", "src/send.go", 12),
        symbol("t", NodeKind::TypeAlias, "SendResult", "src/send.go", 2),
    ];
    graph_project(label, &nodes, &[])
}

fn ids(project: &TestProject, kind: Option<&str>, limit: usize) -> Vec<String> {
    let hits = search_hits(&project.open(), "Send", kind, limit).unwrap();
    hits.into_iter().map(|h| h.node.id).collect()
}

fn rit_generated_files_go_last_and_the_search_order_holds_otherwise() {
    let project = project("hits-order");
    let opened = project.open();
    let raw: Vec<String> = opened
        .search_nodes("Send", &[], 10)
        .unwrap()
        .into_iter()
        .map(|h| h.node.id)
        .collect();
    let mut expected: Vec<String> = raw.iter().filter(|id| *id != "g").cloned().collect();
    expected.push("g".into());
    assert_eq!(ids(&project, None, 10), expected);
}

fn rit_kind_type_is_the_type_alias_kind_and_an_unknown_kind_finds_nothing() {
    let project = project("hits-kind");
    assert_eq!(ids(&project, Some("type"), 10), ["t"]);
    assert_eq!(ids(&project, Some("method"), 10), ["k"]);
    assert_eq!(ids(&project, Some(""), 10).len(), 3);
    assert!(ids(&project, Some("gadget"), 10).is_empty());
    assert_eq!(ids(&project, None, 1).len(), 1);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_generated_files_go_last_and_the_search_order_holds_otherwise,
        rit_kind_type_is_the_type_alias_kind_and_an_unknown_kind_finds_nothing,
    );
}
