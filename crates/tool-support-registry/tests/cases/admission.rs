use graph_api::StoreBatch;
use project_fake::FakeProject;
use serde_json::Value;
use tool_session_fake::Session;
use std::path::Path;
use std::sync::Arc;
use tool_protocol::{RepoAnchor, ToolCall};

pub fn open_table() -> Arc<Session> {
    Arc::new(Session::default())
}

pub fn completed(root: &Path) -> Arc<Session> {
    let mut session = Session::default();
    session.insert(Arc::new(FakeProject::with_rows(root, &StoreBatch::default()).unwrap()), None);
    Arc::new(session)
}

pub fn wire_call(path: &Path, anchor: &Path, args: Value, projects: &Arc<Session>) -> ToolCall {
    ToolCall {
        project_path: path.into(),
        focus: Vec::new(),
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: anchor.into(), root: anchor.into(), common_dir: None },
        projects: projects.clone(),
    }
}

// Selection requires an initialized schema even when the project it opens lives in memory.
pub fn index_at(root: &Path) {
    std::fs::create_dir_all(root).unwrap();
    store::Store::open_writer(&store::location::database_path(root)).unwrap().close().unwrap();
}
