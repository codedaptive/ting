use super::await_lineage::await_lineage;
use super::naming_unread::naming_unread;
use ::serde_json::Value;
use ::server_core::anchor::status_lineage_read_of;
use ::server_core::deadline::{spawn_read, Deadline, SystemClock};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{SessionCall, Tool, ToolCall, ToolResult};
use ::shared::git::default_vcs;
use ::tool_status::handlers::status::{handle_status, StatusLineage};
use ::tool_status::registry::StatusTool;
use ::tool_support::project::IndexedProject;
use ::tool_support::registry::call_data_folder;
use std::sync::Arc;

pub struct StatusLineageTool {
    pub status: StatusTool,
}

impl Tool for StatusLineageTool {
    fn name(&self) -> &str {
        self.status.name()
    }

    fn definition(&self) -> Value {
        self.status.definition()
    }

    fn asks_for_queued_job(&self) -> bool {
        self.status.asks_for_queued_job()
    }

    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let deadline = status_deadline(call);
        self.status.project.call_with_answer(call, false, |project, args, mismatch| {
            let lineage = read_lineage(call, project, call_data_folder(None, None), &deadline);
            naming_unread(lineage, |lineage| handle_status(project, args, mismatch, lineage))
        })
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let deadline = status_deadline(call);
        self.status.project.call_with_session_answer(call, session, |project, args, mismatch| {
            let folder = call_data_folder(session.cli_index_root, session.cli_folder);
            let lineage = read_lineage(call, project, folder, &deadline);
            naming_unread(lineage, |lineage| handle_status(project, args, mismatch, lineage))
        })
    }
}

fn status_deadline(call: &ToolCall) -> Deadline {
    Deadline::after(Arc::new(SystemClock), call.projects.status_read_bound())
}

fn read_lineage(
    call: &ToolCall,
    project: &IndexedProject,
    folder: Option<String>,
    deadline: &Deadline,
) -> Option<StatusLineage> {
    let projects = call.projects.clone();
    let root = project.root().to_path_buf();
    let read = spawn_read(move || {
        status_lineage_read_of(&default_vcs(), projects.status_registry_state().as_deref(), &root, folder.as_deref())
    });
    await_lineage(&read, deadline)
}
