use ::tool_protocol::FreshSyncError;
use project_fake::session::RecordingSync;
use tool_protocol::ProjectHandle;
use project_fake::FakeProject;
use tool_support_revision::catch_up;

#[test]
fn catch_up_syncs_the_root_once_and_swallows_a_sync_error() {
    let project = FakeProject::new("/fixture");
    for (name, fails) in [("sync succeeds", false), ("sync error swallowed", true)] {
        let answer = if fails { Err(FreshSyncError::NoBuilder) } else { Ok(1) };
        tool_protocol::contracts::fresh_sync::immediate(
            &RecordingSync::new(|_| answer.clone()), project.root(), answer.clone(),
        );
        let sync = RecordingSync::new(|_| answer.clone());
        catch_up(&project, &sync);
        assert_eq!(*sync.roots.lock().unwrap(), vec![project.root().to_path_buf()], "{name}");
    }
}
