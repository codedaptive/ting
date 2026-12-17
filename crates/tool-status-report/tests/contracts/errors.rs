use project_fake::FakeProject;
use shared_model::Language;
use tool_status_report::handle_status;
use tool_protocol::ProjectHandle;

#[test]
fn a_store_error_is_a_tool_failure_without_an_index_footer() {
    let repo = FakeProject::new("/project");
    repo.record_error(graph_data::GraphError::InvalidRow("column indexed_at".into()));
    let result = handle_status(&repo, &Default::default(), None);
    let text = &result.content[0].text;
    assert!(result.is_error && text.contains("column indexed_at"), "{text}");
    assert!(!text.contains("Index:"));
}

#[test]
fn successful_status_ends_with_the_read_index_state() {
    let repo = FakeProject::with_rows("/project", &graph_data::StoreBatch {
        files: &[project_fake::record("a.rs", Language::Rust, "", 1)], ..Default::default()
    }).unwrap();
    let result = handle_status(&repo, &Default::default(), None);
    let text = &result.content[0].text;
    assert!(!result.is_error && text.contains("**Files indexed:** 1"), "{text}");
    assert!(text.ends_with("\n\nIndex: no revision write 1"), "{text}");
    assert!(!text.contains("Stale:"));
}
