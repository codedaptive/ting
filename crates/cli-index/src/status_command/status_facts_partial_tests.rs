use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{Counts, IndexSync};
use ::server_core::deadline::Deadline;
use ::server_core::projects::{open_fake_project, OpenProjects, StatusLineageRead};
use ::server_core::protocol::{CliCommandCall, CliCommandRequest};
use std::path::Path;
use std::sync::Arc;

#[test]
fn partial() {
    let request = CliCommandRequest {
        command: "status".into(), args: vec![], launch_dir: "/repo/src".into(), start: "/repo/src".into(),
        start_is_root: false, folder: Some(".custom".into()), glyphs: serde_json::Value::Null,
        env: Default::default(), stdin: None,
    };
    let call = CliCommandCall {
        request: &request, index_root: "/repo".into(), status_registry: None,
        projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
        layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false,
        fresh_sync: None, savings: None, deadline: Deadline::unbounded(), not_read_in_time: vec!["indexSync"],
    };
    let facts = StatusFacts::partial(&call, None, vec![Counts]);
    assert_eq!(facts.project_path, Path::new("/repo"));
    assert_eq!(facts.index_path, Path::new("/repo/.custom"));
    assert_eq!(facts.lineage, Some(StatusLineageRead::NotRead));
    assert_eq!(facts.not_read_in_time, [Counts, IndexSync]);
}
