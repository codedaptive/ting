use super::status_part::StatusPart::{self, Changes, Counts, Files, Index};
use ::cli_support::Glyphs;
use serde_json::json;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn render_unread_index(
    root: &Path,
    index_path: &Path,
    facts: Option<&::index::IndexBuildFacts>,
    builder_late: &[&str],
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let parts = facts.is_none().then_some(Index).into_iter()
        .chain([Counts, Files, Changes])
        .chain(StatusPart::late_builder(builder_late));
    if json {
        let mut report = json!({
            "initialized": true,
            "version": env!("CARGO_PKG_VERSION"),
            "projectPath": root.display().to_string(),
            "indexPath": index_path.display().to_string(),
            "notReadInTime": parts.flat_map(StatusPart::json_keys).collect::<Vec<_>>(),
        });
        if let Some(facts) = facts {
            report["index"] = json!({
                "builtWithVersion": facts.built_with_version,
                "builtWithExtractionVersion": facts.built_with_extraction_version,
                "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION,
                "state": facts.state.map(::index::index_state_value),
            });
        }
        return writeln!(out, "{report}");
    }
    let c = &g.colors;
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), root.display())?;
    if let Some(facts) = facts {
        writeln!(out, "{}   {}, built with {} (extraction {})",
            c.paint(c.cyan, "Index:"),
            facts.state.map(::index::index_state_value).unwrap_or("unknown"),
            facts.built_with_version.as_deref().unwrap_or("unknown"),
            facts.built_with_extraction_version.map(|n| n.to_string()).as_deref().unwrap_or("unknown"),
        )?;
    }
    writeln!(out, "Not read in time: {}", parts.map(StatusPart::text_name).collect::<Vec<_>>().join(", "))
}
