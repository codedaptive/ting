// codechi:test zit
use super::fake_tool::echo;
use super::{Tool, ToolCall};
use crate::anchor::RepoAnchor;
use crate::projects::open_fake_project;
use crate::projects::OpenProjects;
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::Arc;

#[test]
fn zut_tools_ask_for_the_queued_job_by_default() {
    assert!(echo("echo").asks_for_queued_job());
}

#[test]
fn zut_tools_use_the_builder_by_default() {
    assert!(!echo("echo").answers_without_builder());
}

#[test]
fn a_tool_is_usable_as_a_shared_trait_object() {
    let tool: Box<dyn Tool> = echo("echo");
    fn assert_send_sync<T: Send + Sync + ?Sized>(_: &T) {}
    assert_send_sync(tool.as_ref());
    assert_eq!(tool.name(), "echo");
    assert_eq!(tool.definition()["name"], json!("echo"));
    let call = ToolCall {
        project_path: PathBuf::from("/r/src"),
        focus: vec!["src".into()],
        args: Map::new(),
        anchor: RepoAnchor {
            launch_dir: "/r".into(),
            root: "/r".into(),
            common_dir: None,
        },
        projects: Arc::new(OpenProjects::new(open_fake_project(), None)),
    };
    let text = tool.call(&call).unwrap().content[0].text.clone();
    let echoed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(echoed["projectPath"], json!("/r/src"));
    assert_eq!(echoed["focus"], json!(["src"]));
}
