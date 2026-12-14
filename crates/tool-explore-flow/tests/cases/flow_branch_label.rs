use shared_model::{Node, NodeKind};
use explore_fixtures::indexed_source;
use graph_reader::contracts::rows::{edge, t_node};
use shared_model::EdgeKind;
use tool_explore_flow::flow_branch_label;

#[test]
fn real_native_grammar_labels_only_unchanged_indexed_source_and_errors_do_not_become_unconditional() {
    let caller = Node { file_path: "a.ts".into(), end_line: 4, ..t_node("alpha", NodeKind::Function) };
    let text = "function alpha() {\n if (ready) {\n  run();\n }\n}";
    let tree = indexed_source(&caller, text);
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    let path = project.root.join("a.ts");
    let mut call = edge("alpha", "run", EdgeKind::Calls, Some(3));
    call.column = Some(2);
    assert_eq!(flow_branch_label(&project, &caller, &call).unwrap(), "ready");
    project.sources.insert(&path, text, 1001);
    assert_eq!(flow_branch_label(&project, &caller, &call).unwrap(), "");
    project.sources.insert(&path, "changed", 1000);
    std::fs::write(&path, "changed").unwrap();
    assert_eq!(flow_branch_label(&project, &caller, &call).unwrap(), "");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(flow_branch_label(&project, &caller, &call).unwrap(), "");
}
