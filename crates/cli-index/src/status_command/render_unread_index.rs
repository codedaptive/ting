use super::status_part::StatusPart::{self, Changes, Counts, Files, Index};
use ::cli_support::Glyphs;
use serde_json::json;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn render_unread_index(
    root: &Path,
    index_path: &Path,
    builder_late: &[&str],
    json: bool,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let parts = [Index, Counts, Files, Changes].into_iter().chain(StatusPart::late_builder(builder_late));
    if json {
        let report = json!({
            "initialized": true,
            "version": env!("CARGO_PKG_VERSION"),
            "projectPath": root.display().to_string(),
            "indexPath": index_path.display().to_string(),
            "notReadInTime": parts.flat_map(StatusPart::json_keys).collect::<Vec<_>>(),
        });
        return writeln!(out, "{report}");
    }
    let c = &g.colors;
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), root.display())?;
    writeln!(out, "Not read in time: {}", parts.map(StatusPart::text_name).collect::<Vec<_>>().join(", "))
}
