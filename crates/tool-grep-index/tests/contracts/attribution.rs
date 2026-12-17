use serde_json::json;
use tool_grep_index::grep_index;
use project_fake::node;
use project_fake::FakeProject;
use graph_data::StoreBatch;
use tool_support_grep::GrepOptions;

#[test]
fn strict_removes_questionable_calls_and_changed_files_lose_attribution() {
    let nodes = [
        node("target", "target", "function", "rust", "a.rs", 1),
        node("caller", "caller", "function", "rust", "b.rs", 1),
    ];
    let mut call = project_fake::edge("caller", "target", serde_json::Value::Null, 1);
    call.metadata = json!({"resolvedBy":"fuzzy"}).as_object().cloned();
    let repo = shared::test_support::TempDir::new("grep-attribution");
    let row = project_fake::record("a.rs", shared_model::Language::Rust, "needle", 1);
    let mut project = FakeProject::with_rows(&repo.path, &StoreBatch {
        nodes: &nodes, edges: &[call], files: &[row], ..Default::default()
    }).unwrap();
    std::fs::write(repo.join("a.rs"), "needle").unwrap();
    project.sources.insert(repo.join("a.rs"), "needle", 1000);
    let groups = |project: &FakeProject, strict| grep_index(project, "needle", &GrepOptions { strict, ..Default::default() }).unwrap().groups;
    let regular = &groups(&project, false)[0];
    assert_eq!((regular.in_degree, regular.questionable_in_degree), (1, Some(1)));
    let strict = &groups(&project, true)[0];
    assert_eq!((strict.in_degree, strict.questionable_in_degree), (0, None));
    std::fs::write(repo.join("a.rs"), "needle one\nneedle two\n").unwrap();
    project.sources.insert(repo.join("a.rs"), "needle one\nneedle two\n", 2000);
    let changed = groups(&project, false);
    assert_eq!(changed.len(), 1);
    assert!(changed[0].stale && changed[0].symbol.is_none());
    assert_eq!(changed[0].hits.len(), 2);
    assert_eq!(changed[0].hits[1].text, "needle two");
}
