use super::collect_deferred_parts::collect_deferred_parts;
use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;
use ::index::read_index_status_facts;
use ::repo_state::count_changes_since_index;
use ::server_core::deadline::spawn_read;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::CliCommandCall;
use ::store::{StateRead, StoreError};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::watcher::project_scan_config_in;
use std::sync::{mpsc::Receiver, Arc};

pub(super) fn read_deferred_parts(
    call: &CliCommandCall<'_>,
    handle: Arc<dyn ProjectHandle>,
    facts: &mut StatusFacts,
) -> Result<(), String> {
    let initial = facts.clone();
    let counts = start(&handle, move |project| {
        read_status_facts(project.graph().store(), initial.clone())
    });
    let files = start(&handle, |project| {
        read_index_status_facts(project.graph().store(), project.root())
    });
    let index_path = facts.index_path.clone();
    let changes = start(&handle, move |project| {
        let scan = project_scan_config_in(project.root(), &index_path.file_name().unwrap_or_default().to_string_lossy());
        count_changes_since_index(project.root(), project.graph().store(), &scan)
    });
    collect_deferred_parts(&call.deadline, facts, counts, files, changes, &call.not_read_in_time)
}

fn start<T: Send + 'static>(
    handle: &Arc<dyn ProjectHandle>,
    read: impl FnMut(&IndexedProject) -> Result<T, StoreError> + Send + 'static,
) -> Receiver<Result<StateRead<T>, String>> {
    let handle = handle.clone();
    spawn_read(move || {
        with_indexed_project(handle.as_ref(), |project| project.read_state(read))
            .ok_or_else(|| format!("the project at {} is not an indexed project", handle.root().display()))?
            .map_err(|error| error.to_string())
    })
}
