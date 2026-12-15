use project_fake::FakeProject;
use cli_host_hook_index::IndexedHookIndex;
use cli_hook_api::HookIndex;

#[test]
fn symbol_miss_clears_the_pending_error() {
    let project = FakeProject::new("/fixture");
    let index = IndexedHookIndex { project: std::sync::Arc::new(project),
        mismatch: |_, _| unreachable!(), explore: |_, _, _| unreachable!(),
    };
    index.project.record_error(graph_data::GraphError::ReadOnly);
    assert!(!index.has_symbol("missing"));
    assert!(index.project.take_error().is_none());
}

#[test]
fn index_reads() {
    let nodes: Vec<_> = ["Order", "A", "B", "C", "D", "E", "F"].into_iter().map(|prefix| {
        let name = format!("{prefix}StateMachine");
        project_fake::node(&name, &name, "class", "typescript", "orders.ts", 2)
    }).collect();
    let rows = graph_data::StoreBatch { nodes: &nodes, ..Default::default() };
    let project = std::sync::Arc::new(FakeProject::with_rows("/fixture", &rows).unwrap());
    let weak = std::sync::Arc::downgrade(&project);
    let index = IndexedHookIndex {
        project,
        mismatch: |_, _| None,
        explore: |project, args, _| {
            let name = args["query"].as_str().unwrap();
            let nodes = project.reader().nodes_by_name(name);
            tool_protocol::ToolResult::text(nodes[0].name.clone())
        },
    };
    cli_hook_api::contracts::index(Box::new(index), std::path::Path::new("/fixture"), |row| (&row.name, &row.file_path), || weak.upgrade().is_none());
}
