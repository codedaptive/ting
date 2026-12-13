//! Whether a tool's answer said there are none.
use serde_json::Value;

use crate::answer_json::answer_json;

/// How a known line is found in an answer's body.
enum Known {
    /// The first non-blank line, without the CLI's info glyph (`ℹ`, or `[i]` in its ASCII mode) and the space after
    /// it, starts with the first text and holds the second.
    First(&'static str, &'static str),
    /// Some line, trimmed, is the text.
    AnyIs(&'static str),
    /// Some line, trimmed, starts with the text.
    AnyStarts(&'static str),
}

/// The lines with which the tools answer that there are none: Tessera's ports of the fork's text in tool-nav
/// handle_search.rs, tool-support nothing_in_focus_text.rs, cli-nav print_query_text.rs, tool-support
/// neighbour_answer.rs, tool-node handle_node_js_offset.rs, tool-nav handle_impact.rs, cli-nav
/// format_symbol_not_found.rs and tool-blast text_report.rs, Tessera's not-found line in tool-node node_parts.rs,
/// tool-nav impact_parts.rs and tool-support neighbour_parts.rs (`No symbol "X" found in the index`), and the server
/// spec's rule 47 wording for a callers answer with none (`No callers found in the index for "X"`). An empty entry set
/// from a body the readers cannot place, or from a failed run, is no evidence that the answers match, so only an
/// answer that said none counts (each core answer matches, the same symbols, files and lines; output text is not
/// compared).
/// The sectioned callers form, every section's entry `- (no callers)` or `- (no callers found in the index)`, is
/// recognised by `every_entry_empty`, not by a KNOWN line.
const KNOWN: [Known; 9] = [
    Known::First("No results found for \"", ""),
    Known::First("No results inside this session's focus (", ""),
    Known::First("No callers found for \"", ""),
    Known::First("No callers found in the index for \"", ""),
    Known::First("No callees found for \"", ""),
    Known::First("Symbol \"", "\" not found"),
    Known::First("No symbol \"", "\" found in the index"),
    Known::AnyIs("no indexed dependents outside the changed files themselves"),
    Known::AnyStarts("no indexed dependents inside this session's focus ("),
];

/// The run exited 0 (its `--- exit 0 ---` line) and its body (the lines before the first `--- ` line) is blank,
/// empty JSON, holds a KNOWN line, or is a sectioned callers answer whose every entry line is an empty-callers line.
pub fn said_none(text: &str) -> bool {
    let body: Vec<&str> = text.lines().take_while(|l| !l.starts_with("--- ")).collect();
    text.lines().find_map(|l| l.strip_prefix("--- exit ")?.strip_suffix(" ---")?.parse::<i64>().ok()) == Some(0)
        && (body.iter().all(|l| l.trim().is_empty())
            || empty_json(text)
            || holds_known(&body)
            || every_entry_empty(&body))
}

/// At least one entry line (trimmed, starting `- `), and each says the section has no callers: the fork prints
/// `- (no callers)` under each definition's heading, Tessera prints `- (no callers found in the index)`, the section
/// form of rule 47's `No callers found in the index` line (tool-support's neighbour_sections.rs:32).
/// Headings, `> ` note lines and `Complete.` are not entry lines. One real entry beside an empty one is not none.
fn every_entry_empty(body: &[&str]) -> bool {
    let mut entries = body.iter().map(|l| l.trim()).filter(|l| l.starts_with("- ")).peekable();
    entries.peek().is_some()
        && entries.all(|l| l == "- (no callers)" || l == "- (no callers found in the index)")
}

/// `[]`, or an object each of whose values is an empty array (`{}` included).
fn empty_json(text: &str) -> bool {
    match answer_json(text) {
        Some(Value::Array(items)) => items.is_empty(),
        Some(Value::Object(fields)) => fields.values().all(|v| v.as_array().is_some_and(Vec::is_empty)),
        _ => false,
    }
}

fn holds_known(body: &[&str]) -> bool {
    let first = body.iter().map(|l| l.trim()).find(|l| !l.is_empty())
        .map(|l| ["ℹ", "[i]"].iter().find_map(|g| l.strip_prefix(g)).unwrap_or(l).trim_start());
    KNOWN.iter().any(|known| match *known {
        Known::First(start, holds) => first.is_some_and(|f| f.starts_with(start) && f.contains(holds)),
        Known::AnyIs(line) => body.iter().any(|l| l.trim() == line),
        Known::AnyStarts(start) => body.iter().any(|l| l.trim().starts_with(start)),
    })
}
