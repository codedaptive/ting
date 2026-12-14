use serde_json::json;
use shared::{EdgeKind, NodeKind};
use tool_grep_index::grep_index;
use graph_reader::contracts::rows::edge;
use project_fake::test_graph::{source_project, symbol};
use tool_support::text_search::GrepOptions;

#[test]
fn strict_removes_questionable_calls_and_changed_files_lose_attribution() {
    let nodes = [
        symbol("target", NodeKind::Function, "target", "a.rs", 1),
        symbol("caller", NodeKind::Function, "caller", "b.rs", 1),
    ];
    let mut call = edge("caller", "target", EdgeKind::Calls, None);
    call.metadata = json!({"resolvedBy":"fuzzy"}).as_object().cloned();
    let dir = shared::test_support::TempDir::new("grep-attribution");
    let repo = source_project(dir.path.to_str().unwrap(), &[("a.rs", "needle"), ("b.rs", "")], &nodes, &[call]);
    let project = repo;
    std::fs::write(dir.join("a.rs"), "needle").unwrap();
    let groups = |strict| grep_index(&project, "needle", &GrepOptions { strict, ..Default::default() }).unwrap().groups;
    let regular = &groups(false)[0];
    assert_eq!((regular.in_degree, regular.questionable_in_degree), (1, Some(1)));
    let strict = &groups(true)[0];
    assert_eq!((strict.in_degree, strict.questionable_in_degree), (0, None));
    let changed_text = "needle one\nneedle two\n";
    project.sources.overwrite(&dir.join("a.rs"), changed_text, 2).unwrap();
    std::fs::write(dir.join("a.rs"), changed_text).unwrap();
    let changed = groups(false);
    assert_eq!(changed.len(), 1);
    assert!(changed[0].stale && changed[0].symbol.is_none());
    assert_eq!(changed[0].hits.len(), 2);
    assert_eq!(changed[0].hits[1].text, "needle two");
}
