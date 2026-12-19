use ::cli_support::Glyphs;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn index_facts_header(
    root: &Path,
    facts: Option<&::index::IndexBuildFacts>,
    g: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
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
    Ok(())
}
