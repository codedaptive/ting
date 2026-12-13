use serde_json::json;

use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use super::indexed_repo::IndexedRepo;

fn rit_answers_the_callers_of_the_symbol() {
    let nodes = [
        symbol("run", NodeKind::Function, "run", "src/cli.rs", 10),
        symbol("main", NodeKind::Function, "main", "src/main.rs", 3),
    ];
    let project = graph_project(
        "callers-handler",
        &nodes,
        &[edge("main", "run", EdgeKind::Calls)],
    );
    let args = json!({"symbol": "run"}).as_object().unwrap().clone();
    let result = handle_callers(&project.open(), &args, None);
    assert_eq!(
        result.content[0].text,
        "**Callers of run (1 found)**\n\n- main (function) - src/main.rs:3\n\nComplete.\nIndex: no revision write 1"
    );
}

fn zit_callers_text_lists_a_gone_caller_file() {
    let repo = IndexedRepo::new("callers-gone-text", &[
        ("target.ts", "export function crossTarget() {}\n"),
        ("caller.ts", "export function crossCaller() { crossTarget(); }\n"),
    ]);
    std::fs::remove_file(repo.root().join("caller.ts")).unwrap();
    let args = json!({"symbol": "crossTarget"}).as_object().unwrap().clone();
    let result = handle_callers(&repo.project(), &args, None);
    let text = &result.content[0].text;
    assert!(!result.is_error, "{text}");
    assert!(text.contains("crossCaller"), "{text}");
    assert!(text.lines().any(|line| line == "Stale: caller.ts"), "{text}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_answers_the_callers_of_the_symbol,
        zit_callers_text_lists_a_gone_caller_file,
    );
}
