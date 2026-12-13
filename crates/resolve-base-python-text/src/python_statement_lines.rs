//! The statement-level lines of a Python scope: the body scan the fork's `pythonDefStatements` and
//! `pythonScopeText` share.

use std::sync::LazyLock;

use ::regex::Regex;

use super::{python_blank_string_contents, python_bracket_depth, python_indent, python_line_at, PythonStatementLine};

/// Fork `^(?:async\s+)?(?:def|class)\s+(\w+)` (name-matcher.ts:863 and :28160), `\w` ASCII.
static NESTED: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:async\s+)?(?:def|class)\s+([A-Za-z0-9_]+)").ok());

/// The statement-level lines among the 1-based lines `numbers`, in order. Every line steps the bracket depth and the
/// trailing-`\` flag, strings blanked. A line that continues an earlier one (an open bracket or a trailing `\`) is
/// appended to the open entry's `joined` after a space, or dropped when no entry is open; a blank line continuing one
/// is appended too (a lone space) and, having no trailing `\`, ends a `\` continuation; any other blank line is
/// skipped; a line deeper
/// than the header of a nested `def` or `class` lies in that body and is skipped; every other line is an entry, a
/// nested header (its name in `nested`, never for the line `own_header`) or a statement line, which stays open for
/// the lines continuing it.
///
/// `pythonScopeText` (name-matcher.ts:842-870) is this scan over the scope's lines from its first, `own_header` that
/// first line, reading `joined`. `pythonDefStatements` (name-matcher.ts:28144-28167) checks blankness before it steps
/// the depth, so a blank line never ends a trailing `\`: it is this scan over the non-blank lines only (a non-blank
/// line stays non-blank once blanked, the quotes kept), with no `own_header`, reading `text`.
pub fn python_statement_lines(
    lines: &[String],
    numbers: impl IntoIterator<Item = usize>,
    own_header: Option<usize>,
) -> Vec<PythonStatementLine> {
    let mut out: Vec<PythonStatementLine> = Vec::new();
    let (mut depth, mut continued, mut open) = (0, false, false);
    let mut nested_indent: Option<usize> = None;
    for k in numbers {
        let raw = python_line_at(lines, k);
        let blanked = python_blank_string_contents(raw);
        let inside = depth > 0 || continued;
        depth = blanked.chars().fold(depth, |d, c| python_bracket_depth(c, d));
        continued = blanked.trim_end().ends_with('\\');
        let text = blanked.trim();
        let unslashed = text.strip_suffix('\\').unwrap_or(text);
        if inside {
            if let Some(last) = out.last_mut().filter(|_| open) {
                last.joined.push(' ');
                last.joined.push_str(unslashed);
            }
            continue;
        }
        if text.is_empty() {
            continue;
        }
        open = false;
        if nested_indent.is_some_and(|outer| python_indent(raw) > outer) {
            continue;
        }
        let nested = (own_header != Some(k)).then(|| nested_name(text)).flatten();
        nested_indent = nested.as_ref().map(|_| python_indent(raw));
        open = nested.is_none();
        out.push(PythonStatementLine { line: k, text: text.to_string(), joined: unslashed.to_string(), nested });
    }
    out
}

/// The name a nested `def` or `class` header binds.
fn nested_name(text: &str) -> Option<String> {
    NESTED.as_ref()?.captures(text)?.get(1).map(|m| m.as_str().to_string())
}
