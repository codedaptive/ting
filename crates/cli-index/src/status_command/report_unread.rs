use super::deadline_index_facts::deadline_index_facts;
use super::render_unread_index::render_unread_index;
use super::status_part::StatusPart;
use ::builder::registry::{project_layer_of, ProjectKind};
use ::cli_support::Glyphs;
use ::index::IndexBuildFacts;
use ::server_core::protocol::CliCommandCall;
use ::store::location::index_dir_in;
use std::io::Write;

pub(super) fn report_unread(
    call: &CliCommandCall<'_>,
    facts: Option<IndexBuildFacts>,
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> Result<Vec<StatusPart>, String> {
    let root = &call.index_root;
    let stacked = is_stack(call);
    let facts = deadline_index_facts(facts, stacked);
    render_unread_index(
        root,
        &index_dir_in(root, call.request.folder.as_deref()),
        (facts.as_ref(), stacked),
        &call.not_read_in_time,
        json,
        g,
        out,
    )
    .map_err(|e| e.to_string())?;
    Ok(vec![if facts.is_some() { StatusPart::Counts } else { StatusPart::Index }])
}

fn is_stack(call: &CliCommandCall<'_>) -> bool {
    call.layer_state.is_some() || call.savings.as_ref().and_then(|s| s.state_dir.as_deref())
        .and_then(|dir| project_layer_of(dir, &call.index_root))
        .is_some_and(|layer| layer.kind == ProjectKind::Overlay)
}
