use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use serde_json::{json, Value};
use server_builder_fake::RecordingBuilder;
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::sync::Arc;

/// The `extraction` of the sync row below, as a build answer on the wire.
pub(super) fn build_json() -> Value {
    json!({
        "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
        "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
        "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
    })
}

pub(super) fn writer() -> RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync> {
    let mut fake = RecordingBuilder::default();
    fake.build = Some(serde_json::from_value(build_json()).unwrap());
    fake
}

pub(super) fn session(builder: Option<Arc<RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>>) -> Session {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let engine = match builder {
        Some(builder) => engine.with_builder(builder),
        None => engine,
    };
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

pub(super) fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc":"2.0","id":3,"method":"ccting/indexWrite","params":params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}
