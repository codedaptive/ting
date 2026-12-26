use super::index_facts_header::index_facts_header;
use super::index_facts_json::index_facts_json;
use super::status_part::StatusPart::{self, Changes, Counts, Files, Index, Store, Worktree};
use ::cli_support::Glyphs;
use serde_json::json;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn render_unread_index(
    root: &Path,
    index_path: &Path,
    (facts, stacked): (Option<&::index::IndexBuildFacts>, bool),
    builder_late: &[&str],
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let parts = facts.is_none().then_some(Index).into_iter()
        .chain([Counts, Files, Changes, Store, Worktree])
        .chain(stacked.then_some(StatusPart::LayerStates))
        .chain(StatusPart::late_builder(builder_late));
    if json {
        let mut report = json!({
            "notReadInTime": parts.flat_map(StatusPart::json_keys).collect::<Vec<_>>(),
        });
        index_facts_json(&mut report, root, index_path, facts);
        return writeln!(out, "{report}");
    }
    index_facts_header(root, facts, g, out)?;
    writeln!(out, "Not read in time: {}", parts.map(StatusPart::text_name).collect::<Vec<_>>().join(", "))
}
