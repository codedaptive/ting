use tool_protocol::ProjectHandle;
use project_fake::FakeProject;

#[test]
fn empty_index_against_an_empty_folder_has_no_pending_files() {
    let root = "/empty-pending";
    let unrecorded = FakeProject::new(root);
    assert_eq!(tool_support_checkpoint::measure_pending(unrecorded.graph(), || unrecorded.count_changes()), None);
    let project = FakeProject::with_rows(root, &graph_data::StoreBatch::default()).unwrap();
    let result = tool_support_checkpoint::measure_pending(project.graph(), || project.count_changes());
    assert_eq!(result, Some(0));
}
