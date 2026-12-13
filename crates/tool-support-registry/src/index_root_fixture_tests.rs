//! Index-root fixtures with real stores and a tool the caller supplies: bare calls or session calls with a trusted builder flag.
//! Index-selection tests can choose anchors containing candidate indexes so admission does not mask selection.

use std::any::Any;
use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::Value;

use server_core_allowlist::allowlist::ToolAllowlist;
use tool_protocol::RepoAnchor;
use server_core_projects::projects::{OpenProjects, ProjectOpener};
use tool_protocol::{SessionCall, Tool, ToolCall, ToolResult};
use shared::{FileRecord, Language, Node, NodeKind};
use store::location::database_path;
use store::{Store, StoreBatch};
use tool_support_project::open_indexed_project;
use tool_support_project::test_project::{file_record, node};

/// One session's opaque slot, as `SessionCall` carries it.
pub type SessionSlot = Mutex<Option<Box<dyn Any + Send + Sync>>>;

/// How a call reaches its tool: `Tool::call`, or `Tool::call_in_session` with the session's trusted builder flag.
#[derive(Clone, Copy, Debug)]
pub enum Form {
    Bare,
    Session { has_builder: bool },
}

/// Every form a root is selected in.
pub const FORMS: [Form; 3] =
    [Form::Bare, Form::Session { has_builder: false }, Form::Session { has_builder: true }];

/// The server's open-project table over the tools' opener; it records each root it opens.
pub fn open_table() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

/// A slot holding 7, which no index-root selection may read or change.
pub fn sentinel_slot() -> SessionSlot {
    Mutex::new(Some(Box::new(7_u32)))
}

/// Whether `slot` still holds the 7 that `sentinel_slot` gave.
pub fn sentinel_kept(slot: &SessionSlot) -> bool {
    slot.lock().unwrap().as_ref().and_then(|value| value.downcast_ref::<u32>()) == Some(&7)
}

/// A call with `path` as its `projectPath`, `args` as its wire arguments, and a session anchored at `anchor`.
pub fn wire_call(path: &Path, anchor: &Path, args: Value, projects: &Arc<OpenProjects>) -> ToolCall {
    let Value::Object(args) = args else { panic!("not an object") };
    ToolCall {
        project_path: path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor { launch_dir: anchor.to_path_buf(), root: anchor.to_path_buf(), common_dir: None },
        projects: projects.clone(),
    }
}

/// Calls `tool` directly or in a session with the selected builder flag, supplied slot and default allowlist.
pub fn answer(tool: &dyn Tool, form: Form, call: &ToolCall, slot: &SessionSlot) -> ToolResult {
    let allowlist = ToolAllowlist::default();
    let answered = match form {
        Form::Bare => tool.call(call),
        Form::Session { has_builder } => {
            tool.call_in_session(call, &SessionCall::new(slot, has_builder, &allowlist))
        }
    };
    answered.expect("the call answers")
}

/// An index at `root` holding one file record and file node per path in `paths`, written as one finished index job at
/// time 1,000 (`Store::finish_index_job`: the index reads complete, write count 1).
pub fn index_at(root: &Path, paths: &[&str]) {
    std::fs::create_dir_all(root).expect("the project folder");
    let nodes: Vec<Node> =
        paths.iter().map(|&path| node(&format!("{path}#0"), NodeKind::File, path, Language::Rust)).collect();
    let records: Vec<FileRecord> = paths.iter().map(|&path| file_record(path, Language::Rust, 1)).collect();
    let writer = Store::open_writer(&database_path(root)).expect("open the writer");
    let batch = StoreBatch { nodes: &nodes, edges: &[], references: &[], files: &records };
    writer.finish_index_job(&batch, &[], 1_000).expect("write the rows as a finished job");
    writer.close().expect("close the writer");
}
