use super::read_status_facts::read_status_facts;
use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::with_index_facts::with_index_facts;
use super::StatusCliCommand;
use ::index::read_index_status_facts;
use ::repo_state::count_changes_since_index;
use ::server_core::deadline::{spawn_read, Deadline};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::CliCommandCall;
use ::store::{StateRead, StoreError};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::watcher::project_scan_config_in;
use std::sync::{mpsc::Receiver, Arc};

struct Deferred<T> {
    part: StatusPart,
    result: Receiver<Result<StateRead<T>, String>>,
}

impl<T: Send + 'static> Deferred<T> {
    fn start(
        part: StatusPart,
        command: &StatusCliCommand,
        handle: &Arc<dyn ProjectHandle>,
        read: impl FnMut(&IndexedProject) -> Result<T, StoreError> + Send + 'static,
    ) -> Self {
        let handle = handle.clone();
        let hold = command.hold.clone();
        let result = spawn_read(move || {
            if let Some(hold) = hold {
                hold(part.text_name());
            }
            with_indexed_project(handle.as_ref(), |project| project.read_state(read))
                .ok_or_else(|| format!("the project at {} is not an indexed project", handle.root().display()))?
                .map_err(|error| error.to_string())
        });
        Self { part, result }
    }

    fn collect(self, deadline: &Deadline, facts: &mut StatusFacts) -> Result<Option<T>, String> {
        match deadline.wait_for(&self.result).transpose()? {
            Some(StateRead::Read { value, .. }) => Ok(Some(value)),
            Some(StateRead::Unsettled { .. }) | None => {
                facts.not_read_in_time.push(self.part);
                Ok(None)
            }
        }
    }
}

pub(super) fn read_deferred_parts(
    command: &StatusCliCommand,
    call: &CliCommandCall<'_>,
    handle: Arc<dyn ProjectHandle>,
    facts: &mut StatusFacts,
) -> Result<(), String> {
    let initial = facts.clone();
    let counts = Deferred::start(StatusPart::Counts, command, &handle, move |project| {
        read_status_facts(project.graph().store(), initial.clone())
    });
    let files = Deferred::start(StatusPart::Files, command, &handle, |project| {
        read_index_status_facts(project.graph().store(), project.root())
    });
    let index_path = facts.index_path.clone();
    let changes = Deferred::start(StatusPart::Changes, command, &handle, move |project| {
        let scan = project_scan_config_in(project.root(), &index_path.file_name().unwrap_or_default().to_string_lossy());
        count_changes_since_index(project.root(), project.graph().store(), &scan)
    });
    if let Some(value) = counts.collect(&call.deadline, facts)? {
        *facts = value;
    }
    if let Some(index) = files.collect(&call.deadline, facts)? {
        *facts = with_index_facts(std::mem::take(facts), index);
    }
    if let Some(value) = changes.collect(&call.deadline, facts)? {
        facts.changes = value;
    }
    for part in [StatusPart::LayerBuild, StatusPart::IndexSync] {
        if call.not_read_in_time.contains(&part.json_keys()[0]) {
            facts.not_read_in_time.push(part);
        }
    }
    Ok(())
}
