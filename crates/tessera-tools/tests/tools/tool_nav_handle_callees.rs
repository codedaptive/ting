use serde_json::json;

use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_nav::handlers::callees::handle_callees::handle_callees;

fn rit_answers_the_callees_of_the_symbol() {
    let nodes = [
        symbol("run", NodeKind::Function, "run", "src/cli.rs", 10),
        symbol("helper", NodeKind::Function, "helper", "src/cli.rs", 30),
    ];
    let project = graph_project(
        "callees-handler",
        &nodes,
        &[edge("run", "helper", EdgeKind::Calls)],
    );
    let args = json!({"symbol": "run"}).as_object().unwrap().clone();
    let result = handle_callees(&project.open(), &args, None);
    assert_eq!(
        result.content[0].text,
        "**Callees of run (1 found)**\n\n- helper (function) - src/cli.rs:30\n\nIndex: no revision write 1"
    );
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_answers_the_callees_of_the_symbol,
    );
}
