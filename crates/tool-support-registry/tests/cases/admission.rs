use serde_json::Value;
use project_fake::Table;
use std::path::Path;
use std::sync::Arc;
use root_api::RepoAnchor;
use tool_protocol::ToolCall;

pub fn wire_call(path: &Path, anchor: &Path, args: Value, projects: &Arc<Table>) -> ToolCall {
    ToolCall {
        project_path: path.into(),
        focus: Vec::new(),
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: anchor.into(), root: anchor.into(), common_dir: None },
        projects: projects.clone(),
    }
}
