//! `print_implementations_text`: the text answer (fork 4fdda779 src/bin/codegraph.ts:2984-2998).

use cli_nav_answers::describe_symbol_node;
use super::relation_name::relation_name;
use super::implementation_row::ImplementationRow;
use super::implementations_answer::ImplementationsAnswer;
use ::cli_support::Glyphs;
use ::graph::graph::type_hierarchy::{MAX_DESCENDANTS, MAX_DESCENDANT_DEPTH};
use std::io::{self, Write};

/// Prints the note, then each group's header, subtype rows indented by depth, and the bound line.
pub(super) fn print_implementations_text(
    answer: &ImplementationsAnswer,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    if let Some(note) = &answer.note {
        writeln!(out, "{} {note}", c.paint(c.yellow, glyphs.warn))?;
    }
    for entry in &answer.collected {
        let deeper = if answer.depth > 1 {
            format!(", {} within {} levels", entry.rows.len(), answer.depth)
        } else {
            String::new()
        };
        let header = format!(
            "\nImplementations of {} — {} direct{deeper}:\n",
            describe_symbol_node(&entry.group[0]),
            entry.direct_subtypes
        );
        writeln!(out, "{}", c.paint(c.bold, &header))?;
        if entry.rows.is_empty() {
            writeln!(out, "{}", c.paint(c.dim, "  (none in the index)"))?;
        }
        for row in &entry.rows {
            print_row(row, glyphs, out)?;
        }
        if entry.bounded {
            let bound = format!(
                "\n  …the walk stops at {MAX_DESCENDANTS} subtypes or {MAX_DESCENDANT_DEPTH} levels; more exist."
            );
            writeln!(out, "{}", c.paint(c.dim, &bound))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

/// One subtype: kind, name, relation (with the parent below depth 1), location and tags, indented by depth.
fn print_row(row: &ImplementationRow, glyphs: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &glyphs.colors;
    let relation = match &row.via {
        Some(via) => format!("{} {via}", relation_name(row.relation)),
        None => relation_name(row.relation).to_string(),
    };
    let tags = [(row.test, "[test]"), (row.synthesized, "[synthesized]")]
        .into_iter()
        .filter_map(|(on, tag)| on.then_some(tag))
        .collect::<Vec<_>>()
        .join(" ");
    let tags = if tags.is_empty() { tags } else { format!("  {}", c.paint(c.dim, &tags)) };
    writeln!(
        out,
        "  {}{}{}  {}  {}{tags}",
        (1..row.depth).map(|_| "  ").collect::<String>(),
        c.paint(c.dim, &format!("{:<10}", row.node.kind.to_string())),
        row.node.name,
        c.paint(c.dim, &relation),
        c.paint(c.cyan, &format!("{}:{}", row.node.file_path, row.node.start_line)),
    )
}
