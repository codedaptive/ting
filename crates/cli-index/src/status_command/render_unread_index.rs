use super::index_facts_header::index_facts_header;
use super::index_facts_json::index_facts_json;
use super::status_facts::StatusFacts;
use ::cli_support::Glyphs;
use serde_json::json;
use std::io::{self, Write};

pub(super) fn render_unread_index(
    status: &StatusFacts,
    facts: Option<&::index::IndexBuildFacts>,
    store_format: Option<i32>,
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if json {
        let mut report = json!({});
        index_facts_json(&mut report, &status.project_path, &status.index_path, facts, store_format);
        status.add_read_parts(&mut report);
        return writeln!(out, "{report}");
    }
    index_facts_header(&status.project_path, facts, store_format, g, out)?;
    status.write_lineage(out)?;
    if let Some(message) = status.unread_message() {
        writeln!(out, "{message}")?;
    }
    Ok(())
}
