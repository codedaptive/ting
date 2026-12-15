use cli_host_forms::ToolFormIndexGate;
use project_fake::{FakeProject, Table};
use std::path::Path;
use std::sync::Arc;
use tool_protocol::contracts;

#[test]
fn rit_uncovered_only_for_a_nested_repository_the_index_holds_nothing_under() {
    let rows = [
        ("blast", false, "vendor/child", true),
        ("orphans", false, "vendor/child", true),
        ("explore", false, "vendor/child", false),
        ("blast", true, "vendor/child", false),
        ("orphans", true, "vendor/child", false),
        ("blast", false, "src", false),
    ];
    for (tool, covered, start, expected) in rows {
        let root = Path::new("/repo");
        let path = if covered { "vendor/child/src/deep/sub/leaf.ts" } else { "vendor/child-other/leaf.ts" };
        let files = [project_fake::record(path, shared_model::Language::Typescript, "", 0)];
        let rows = graph_data::StoreBatch { files: &files, ..Default::default() };
        let mut projects = Table::default();
        projects.register(None, Arc::new(FakeProject::with_rows(root, &rows).unwrap()));
        let gate = ToolFormIndexGate(|start, root| {
            start.starts_with(root.join("vendor/child")).then(|| "vendor/child".into())
        });
        contracts::cli_index_gate(&gate, &projects, root, &[
            (tool, &root.join(start), None, expected),
            (tool, root, None, false),
            (tool, &root.join(start), Some(".missing"), false),
        ]);
    }
}
