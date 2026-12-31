use super::write_format_line::write_format_line;
use ::cli_support::Glyphs;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn index_facts_header(
    root: &Path,
    facts: Option<&::index::IndexBuildFacts>,
    store_format: Option<i32>,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &g.colors;
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    writeln!(out, "{} {}", c.paint(c.cyan, "Project:"), root.display())?;
    writeln!(out, "{}   {}, built with {} (extraction {})",
        c.paint(c.cyan, "Index:"),
        facts.and_then(|f| f.state).map(::index::index_state_value).unwrap_or("unknown"),
        facts.and_then(|f| f.built_with_version.as_deref()).unwrap_or("unknown"),
        facts.and_then(|f| f.built_with_extraction_version)
            .map(|n| n.to_string()).as_deref().unwrap_or("unknown"),
    )?;
    write_format_line(store_format, g, out)
}
