use super::render_stale_layer::render_stale_layer;
use super::status_part::StatusPart;
use super::write_build_line::write_build_line;
use ::cli_support::Glyphs;
use ::server_core::protocol::CliCommandCall;
use ::store::location::index_dir_in;
use ::store::StateRead;
use ::tool_support::handlers::OneStateAnswer;

pub(super) fn report_stale_layer(
    call: &CliCommandCall<'_>,
    facts: Option<&::index::IndexBuildFacts>,
    guidance: StateRead<OneStateAnswer>,
    json: bool,
    g: &Glyphs,
    out: &mut Vec<u8>,
) -> Result<Vec<StatusPart>, String> {
    let root = &call.index_root;
    let index_path = index_dir_in(root, call.request.folder.as_deref());
    render_stale_layer(root, &index_path, facts, guidance, json, g, out).map_err(|e| e.to_string())?;
    write_build_line(call, json, g, out)?;
    Ok(if facts.is_some() { Vec::new() } else { vec![StatusPart::Index] })
}
