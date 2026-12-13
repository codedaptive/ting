//! CLI query output, without relevance scores, ending with the index state it was read from (SPEC-ting-server
//! rule 53).

use cli_nav_answers::{state_member_lines, write_answer_end};
use cli_nav_support::js_number_text;
use ::cli_support::Glyphs;
use ::search::search::rank::SearchResult;
use serde_json::{Map, Value};
use std::io::{self, Write};

/// Paints the fork's text spans (`codegraph.ts:1541-1564` at `4fdda779`): the results, or the no-results info line,
/// and when `cut_at` is set the truncation line naming that limit; then one blank line and the lines of the state
/// `members` (`state_member_lines`): the completeness line when they hold one, a `Stale: <path>` line per stale file,
/// and the `Index:` lines.
pub(crate) fn print_query_text(
    search: &str,
    results: &[SearchResult],
    cut_at: Option<f64>,
    members: Map<String, Value>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut body = Vec::new();
    write_results(search, results, cut_at, glyphs, &mut body)?;
    write_answer_end(&String::from_utf8_lossy(&body), &state_member_lines(&Value::Object(members)), out)
}

/// The fork's answer: the results or the no-results line, then the truncation line.
fn write_results(
    search: &str,
    results: &[SearchResult],
    cut_at: Option<f64>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    if results.is_empty() {
        return writeln!(
            out,
            "{} No results found for \"{search}\"",
            c.paint(c.blue, glyphs.info)
        );
    }
    writeln!(
        out,
        "{}",
        c.paint(c.bold, &format!("\nSearch Results for \"{search}\":\n"))
    )?;
    for result in results {
        let node = &result.node;
        writeln!(
            out,
            "{}{}",
            c.paint(c.cyan, &format!("{:<12}", node.kind.to_string())),
            c.paint(c.white, &node.name)
        )?;
        writeln!(
            out,
            "{}",
            c.paint(c.dim, &format!("  {}:{}", node.file_path, node.start_line))
        )?;
        if let Some(signature) = node.signature.as_deref().filter(|value| !value.is_empty()) {
            writeln!(out, "{}", c.paint(c.dim, &format!("  {signature}")))?;
        }
        writeln!(out)?;
    }
    if let Some(limit) = cut_at {
        writeln!(
            out,
            "{}",
            c.paint(
                c.dim,
                &format!(
                    "Results truncated at {}; pass --limit to widen.",
                    js_number_text(limit)
                )
            )
        )?;
    }
    Ok(())
}
