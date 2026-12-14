use tool_protocol::ProjectHandle;
use project_fake::FakeProject;

#[test]
fn empty_index_against_an_empty_folder_has_no_pending_files() {
    let dir = shared::test_support::TempDir::new("empty-pending");
    let unrecorded = FakeProject::new(&dir.path);
    assert_eq!(tool_support_checkpoint::measure_pending(unrecorded.root(), unrecorded.graph(), unrecorded.sources()), None);
    let project = FakeProject::with_rows(&dir.path, &graph_api::StoreBatch::default()).unwrap();
    let result = tool_support_checkpoint::measure_pending(project.root(), project.graph(), project.sources());
    assert_eq!(result, Some(0));
}
