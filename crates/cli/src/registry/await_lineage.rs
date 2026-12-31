use ::cli_index::status_lineage_of;
use ::server_core::deadline::Deadline;
use ::server_core::projects::StatusLineageRead;
use ::tool_status::handlers::status::StatusLineage;
use std::sync::mpsc::Receiver;

pub(super) fn await_lineage(read: &Receiver<StatusLineageRead>, deadline: &Deadline) -> Option<StatusLineage> {
    deadline.wait_for(read).as_ref().map(status_lineage_of)
}
