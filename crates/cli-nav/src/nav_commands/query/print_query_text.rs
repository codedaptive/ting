//! CLI query output, without relevance scores, ending with the index state it was read from (SPEC-ting-server
//! rule 53).

use super::super::graph::write_answer_end;
use super::super::support::js_number_text;
use ::cli_support::Glyphs;
use ::search::search::rank::SearchResult;
use ::tool_support::completeness::state_end_lines;
use serde_json::{Map, Value};
use std::io::{self, Write};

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
    write_answer_end(&String::from_utf8_lossy(&body), &state_end_lines(&Value::Object(members)), out)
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
