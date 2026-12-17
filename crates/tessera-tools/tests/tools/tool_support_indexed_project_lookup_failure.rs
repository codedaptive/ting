use ::tool_support_project::test_project::{node, TestProject};
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::store_location::database_path;
use ::graph_lookup::SymbolLookupHost;

#[test]
fn rit_nav_rework_failed_symbol_search_keeps_the_error_for_the_callers_report() {
    let project = TestProject::with_rows(
        "lookup-failure",
        &[node("leaf", NodeKind::Function, "src/a.rs", Language::Rust)],
        &[],
        &[],
        true,
    );
    let opened = project.open();
    let conn = rusqlite::Connection::open(database_path(project.root())).unwrap();
    conn.execute(
        "UPDATE nodes SET kind = 'invalid_kind' WHERE id = 'leaf'",
        [],
    )
    .unwrap();
    assert!(SymbolLookupHost::search_nodes(&graph_lookup::ProjectLookup(&opened), "leaf", 10).is_empty());
    let error = opened.graph().take_error();
    assert!(
        error.is_some(),
        "a failed search must retain its error instead of pretending it found no nodes"
    );
    assert!(
        opened.graph().take_error().is_none(),
        "taking clears the error"
    );
    conn.execute("UPDATE nodes SET kind = 'function' WHERE id = 'leaf'", [])
        .unwrap();
    assert!(!SymbolLookupHost::search_nodes(&graph_lookup::ProjectLookup(&opened), "leaf", 10).is_empty());
    assert!(opened.graph().take_error().is_none());
}
