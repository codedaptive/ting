use super::read_deferred_parts::read_deferred_parts;
use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::write_answer::write_answer;
use super::write_build_line::write_build_line;
use ::cli_support::Glyphs;
use ::server_core::projects::{ProjectHandle, StatusLineageRead};
use ::server_core::protocol::{CliCommandCall, QueuePlace};
use ::store::StateRead;
use std::sync::{mpsc::Receiver, Arc};

pub(super) fn finish_report(
    call: &CliCommandCall<'_>,
    handle: Arc<dyn ProjectHandle>,
    mut read: StateRead<StatusFacts>,
    lineage: Option<Receiver<StatusLineageRead>>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> Result<Vec<StatusPart>, String> {
    let place = call.queue_place.as_ref();
    let mut parts = Vec::new();
    if let StateRead::Read { value, .. } = &mut read {
        read_deferred_parts(call, handle, value, lineage)?;
        parts.clone_from(&value.not_read_in_time);
    }
    let syncing = call.layer_state.is_none() && matches!(place, Some(QueuePlace::Queued { .. } | QueuePlace::Running));
    write_answer(read, syncing, json, g, out).map_err(|e| e.to_string())?;
    write_build_line(call, json, g, out)?;
    Ok(parts)
}
