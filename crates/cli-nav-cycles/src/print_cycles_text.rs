//! The `cycles` text report (fork 4fdda779 src/bin/codegraph.ts:3177-3190), ending with its
//! completeness, stale and index lines (SPEC-ting-server rules 53 and 56).

use cli_nav_answers::write_answer_end;
use ::cli_support_terminal::Glyphs;
use ::graph_data::LayerState;
use tool_support_completeness::{completeness_line, Completeness};
use tool_support_state::{index_state_line, stale_file_lines};
use std::io::{self, Write};

/// Files printed per group; `--json` lists them all (fork 4fdda779 src/bin/codegraph.ts:3148-3149).
const CLI_CYCLE_FILES_SHOWN: usize = 12;

/// Prints the report (`print_groups`), one blank line, the `completeness_line` of `completeness`
/// when given, a `Stale: <path>` line per path of `stale` (none when empty) and the `Index:` lines
/// of `states`, each line ending with a newline.
pub(super) fn print_cycles_text(
    cycles: &[Vec<String>],
    completeness: Option<&Completeness>,
    states: &[LayerState],
    stale: &[String],
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut body = Vec::new();
    print_groups(cycles, glyphs, &mut body)?;
    let stale = if stale.is_empty() { String::new() } else { format!("{}\n", stale_file_lines(stale)) };
    let line = completeness.map(|c| format!("{}\n", completeness_line(c))).unwrap_or_default();
    let end = format!("{line}{stale}{}\n", index_state_line(states));
    write_answer_end(&String::from_utf8_lossy(&body), &end, out)
}

/// The green ok line when there are no cycles; otherwise a bold header, then each group numbered from 1
/// with its first twelve files, a dim count of the rest, and an empty line.
fn print_groups(cycles: &[Vec<String>], glyphs: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &glyphs.colors;
    if cycles.is_empty() {
        return writeln!(out, "{} No circular imports found", c.paint(c.green, glyphs.ok));
    }
    let files: usize = cycles.iter().map(Vec::len).sum();
    let plural = if cycles.len() == 1 { "" } else { "s" };
    // The bold span includes both newlines: chalk.bold wraps the whole template (fork 3181).
    writeln!(
        out,
        "{}",
        c.paint(
            c.bold,
            &format!("\nCircular imports: {} group{plural}, {files} files\n", cycles.len())
        )
    )?;
    for (i, group) in cycles.iter().enumerate() {
        writeln!(out, "{}", c.paint(c.cyan, &format!("{}. {} files", i + 1, group.len())))?;
        for file in group.iter().take(CLI_CYCLE_FILES_SHOWN) {
            writeln!(out, "   {file}")?;
        }
        if group.len() > CLI_CYCLE_FILES_SHOWN {
            writeln!(
                out,
                "{}",
                c.paint(
                    c.dim,
                    &format!(
                        "   ... and {} more (--json lists them all)",
                        group.len() - CLI_CYCLE_FILES_SHOWN
                    )
                )
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}
