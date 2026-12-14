use project_fake::FakeProject;
use tool_protocol::ProjectHandle;

#[test]
fn partial_check_preserves_pending_error() {
    let project = FakeProject::new("/fixture");
    project.record_error(store::StoreError::ReadOnly.into());
    let _ = tool_support_folder::is_partial_index(&project);
    assert!(project.take_error().is_some());
}
