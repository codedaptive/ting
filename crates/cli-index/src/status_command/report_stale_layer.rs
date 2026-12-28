use super::render_stale_layer::render_stale_layer;
use super::status_facts::StatusFacts;
use super::status_part::StatusPart;
use super::write_build_line::write_build_line;
use ::cli_support::Glyphs;
use ::server_core::projects::StatusLineageRead;
use ::server_core::protocol::CliCommandCall;
use ::store::StateRead;
use ::tool_support::handlers::OneStateAnswer;
use std::sync::mpsc::Receiver;

pub(super) fn report_stale_layer(
    call: &CliCommandCall<'_>,
    facts: Option<Option<::index::IndexBuildFacts>>,
    store_format: Option<i32>,
    lineage: Option<Receiver<StatusLineageRead>>,
    guidance: StateRead<OneStateAnswer>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> Result<Vec<StatusPart>, String> {
    let mut status = StatusFacts::partial(call, lineage, Vec::new());
    if facts.is_none() {
        status.not_read_in_time.push(StatusPart::Index);
    }
    render_stale_layer(&status, facts.flatten().as_ref(), store_format, guidance, json, g, out)
        .map_err(|e| e.to_string())?;
    write_build_line(call, json, g, out)?;
    Ok(status.not_read_in_time)
}
