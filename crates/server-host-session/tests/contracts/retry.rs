use server_builder_fake::RecordingBuilder;
use super::writer::reply;
use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use serde_json::json;
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn sync_of_a_root_not_held_asks_the_builder_to_hold_it_then_syncs_again() {
    let sync = json!({
        "success": true, "cancelled": false, "filesChecked": 2, "added": ["a.rs"], "modified": [], "removed": [],
        "unchanged": 1, "failed": [], "nodesRemoved": 0, "edgesReattached": 0, "referencesResurrected": 0,
        "extraction": {
            "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
            "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
            "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
        },
        "warnings": []
    });
    let rows = [
        ("held once asked", true, json!({"routed":true,"result":{"filesChanged":1,"sync":sync.clone()}})),
        ("never held", false, json!({"routed":false,"reason":"the index builder does not hold the root"})),
    ];
    for (case, holds, expected) in rows {
        let mut fake = RecordingBuilder::default();
        fake.not_held = Some(watch_sync_errors::WatchSyncError::NotHeld("not held".into()));
        fake.take_holds = holds;
        fake.answer = Some(Ok(Some(serde_json::from_value(sync.clone()).unwrap())));
        let builder = Arc::new(fake);
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        assert_eq!(reply(&session, json!({"root":"/r","op":"sync"}))["result"], expected, "{case}");
        assert_eq!(*builder.holds.lock().unwrap(), vec![(PathBuf::from("/r"), PathBuf::from("/r"), None)], "{case}");
    }
}
