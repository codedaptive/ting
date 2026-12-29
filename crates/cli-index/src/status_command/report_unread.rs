use super::deadline_index_facts::deadline_index_facts;
use super::render_unread_index::render_unread_index;
use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{self, Changes, Counts, Files, Store, Worktree};
use ::cli_support::Glyphs;
use ::index::IndexBuildFacts;
use ::server_core::projects::StatusLineageRead;
use ::server_core::protocol::CliCommandCall;
use std::io::Write;
use std::sync::mpsc::Receiver;

pub(super) fn report_unread(
    call: &CliCommandCall<'_>,
    facts: Option<Option<IndexBuildFacts>>,
    store_format: Option<i32>,
    lineage: Option<Receiver<StatusLineageRead>>,
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> Result<Vec<StatusPart>, String> {
    let index_late = facts.is_none();
    let mut unread = vec![Counts, Files, Changes, Store, Worktree];
    if index_late && store_format.is_some() {
        unread.push(StatusPart::IndexState);
    }
    let status = StatusFacts::partial(call, lineage, unread);
    let facts = deadline_index_facts(facts.flatten(), call.layer_state.is_some());
    render_unread_index(&status, facts.as_ref(), store_format, json, g, out).map_err(|e| e.to_string())?;
    let mut fault_parts = status.not_read_in_time;
    if index_late {
        fault_parts.push(StatusPart::Index);
    }
    Ok(fault_parts)
}
