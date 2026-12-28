use super::index_facts_header::index_facts_header;
use super::index_facts_json::index_facts_json;
use super::stack_index_state::stack_index_state;
use super::status_facts::StatusFacts;
use ::cli_support::Glyphs;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use ::tool_support::handlers::{one_state_json_with_folder, one_state_text_with_folder, OneStateAnswer};
use serde_json::Value;
use std::io::{self, Write};

pub(super) fn render_stale_layer(
    status: &StatusFacts,
    facts: Option<&::index::IndexBuildFacts>,
    store_format: Option<i32>,
    guidance: StateRead<OneStateAnswer>,
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let states = match &guidance {
        StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
    };
    let facts = facts.map(|f| ::index::IndexBuildFacts {
        state: stack_index_state(f.state, states),
        ..f.clone()
    });
    if json {
        let mut report: Value = serde_json::from_str(&text_of(one_state_json_with_folder(guidance, &[], None, 0)))?;
        index_facts_json(&mut report, &status.project_path, &status.index_path, facts.as_ref(), store_format);
        status.add_read_parts(&mut report);
        return writeln!(out, "{report}");
    }
    index_facts_header(&status.project_path, facts.as_ref(), store_format, g, out)?;
    status.write_lineage(out)?;
    if let Some(message) = status.unread_message() {
        writeln!(out, "{message}")?;
    }
    writeln!(out, "{}", text_of(one_state_text_with_folder(guidance, &[], None, 0)))
}

fn text_of(result: ToolResult) -> String {
    result.content.into_iter().map(|content| content.text).collect()
}
