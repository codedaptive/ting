use serde_json::{json, Value};

use ::shared::EdgeKind;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::TestProject;

use ::tool_nav::handlers::impact::handle_impact::handle_impact;

fn answer(project: &TestProject, args: Value) -> String {
    let Value::Object(map) = args else {
        panic!("not an object")
    };
    let result = handle_impact(&project.open(), &map, None);
    assert!(!result.is_error, "{}", result.content[0].text);
    result.content[0].text.clone()
}

/// `dispatch` is called by `main`, which `boot` calls.
fn chain(label: &str) -> TestProject {
    let nodes = [
        symbol(
            "d",
            NodeKind::Function,
            "dispatch",
            "src/commands/mod.rs",
            31,
        ),
        symbol("m", NodeKind::Function, "main", "src/main.rs", 15),
        symbol("b", NodeKind::Function, "boot", "src/boot.rs", 4),
    ];
    let edges = [
        edge("m", "d", EdgeKind::Calls),
        edge("b", "m", EdgeKind::Calls),
    ];
    graph_project(label, &nodes, &edges)
}

fn rit_the_depth_bounds_the_radius() {
    // The query of golden impact/dispatch-depth1.txt (`impact dispatch -d 1`), in the MCP form.
    let project = chain("impact-depth");
    assert_eq!(
        answer(&project, json!({"symbol": "dispatch", "depth": 1})),
        "**Impact: \"dispatch\" affects 2 symbols**\n\n**src/commands/mod.rs:**\ndispatch:31\n\n**src/main.rs:**\nmain:15\n\nMay be missing edges: cut short by depth 1\nIndex: no revision write 1"
    );
    let default = answer(&project, json!({"symbol": "dispatch"}));
    assert!(
        default.starts_with("**Impact: \"dispatch\" affects 3 symbols**"),
        "{default}"
    );
    assert!(
        answer(&project, json!({"symbol": "dispatch", "depth": 1.5})).contains("affects 3 symbols")
    );
}

fn rit_several_definitions_get_a_radius_each() {
    let nodes = [
        Node {
            qualified_name: "Outbox::insert".into(),
            ..symbol("o", NodeKind::Method, "insert", "src/outbox.rs", 44)
        },
        Node {
            qualified_name: "Fed::insert".into(),
            ..symbol("f", NodeKind::Method, "insert", "src/fed.rs", 31)
        },
    ];
    let project = graph_project("impact-groups", &nodes, &[]);
    assert_eq!(
        answer(&project, json!({"symbol": "insert"})),
        "**Impact of insert — 2 distinct definitions (each with its own blast radius; narrow with `file`)**\n\n\
         **Impact: \"Fed::insert (src/fed.rs:31)\" affects 1 symbols**\n\n**src/fed.rs:**\ninsert:31\n\n\n\
         **Impact: \"Outbox::insert (src/outbox.rs:44)\" affects 1 symbols**\n\n**src/outbox.rs:**\ninsert:44\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
    let narrowed = answer(&project, json!({"symbol": "insert", "file": "fed.rs"}));
    assert_eq!(
        narrowed,
        "**Impact: \"insert\" affects 1 symbols**\n\n**src/fed.rs:**\ninsert:31\n\nMay be missing edges: dynamic dispatch can reach insert\nIndex: no revision write 1"
    );
}

fn rit_a_missing_symbol_is_not_found() {
    let project = chain("impact-missing");
    assert_eq!(
        answer(&project, json!({"symbol": "zzzqqq"})),
        "No symbol \"zzzqqq\" found in the index\n\nComplete.\nIndex: no revision write 1"
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_the_depth_bounds_the_radius,
        rit_several_definitions_get_a_radius_each,
        rit_a_missing_symbol_is_not_found,
    );
}
