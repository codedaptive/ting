use super::index_facts_header::index_facts_header;
use super::index_facts_json::index_facts_json;
use super::status_part::StatusPart::Index;
use ::cli_support::Glyphs;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use ::tool_support::handlers::{one_state_json_with_folder, one_state_text_with_folder, OneStateAnswer};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::path::Path;

pub(super) fn render_stale_layer(
    root: &Path,
    index_path: &Path,
    facts: Option<&::index::IndexBuildFacts>,
    guidance: StateRead<OneStateAnswer>,
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if json {
        let mut report: Value = serde_json::from_str(&text_of(one_state_json_with_folder(guidance, &[], None, 0)))?;
        index_facts_json(&mut report, root, index_path, facts);
        if facts.is_none() {
            report["notReadInTime"] = json!(Index.json_keys());
        }
        return writeln!(out, "{report}");
    }
    index_facts_header(root, facts, g, out)?;
    if facts.is_none() {
        writeln!(out, "Not read in time: {}", Index.text_name())?;
    }
    writeln!(out, "{}", text_of(one_state_text_with_folder(guidance, &[], None, 0)))
}

fn text_of(result: ToolResult) -> String {
    result.content.into_iter().map(|content| content.text).collect()
}
