//! `declared_forward`: whether a nested Pascal routine is declared `forward` above a line.

use std::sync::OnceLock;

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_model::Node;
use regex::Regex;

use resolve_pascal_outline::blank_pascal_comments;

/// How many lines after a header its parameters are followed for the `forward;` (pascal-scope.ts:404).
const PARAMETER_LINES: usize = 4;

fn header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(\s*)(?:class\s+)?(?:procedure|function|constructor|destructor)\s+([A-Za-z_]\w*)")
            .expect("literal regex")
    })
}

fn forward_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\bforward\s*;").expect("literal regex"))
}

/// Whether, going up from `line`, a header of the routine's name indented as its own (its start column) ends in
/// `forward;` before a header indented less, the routine both are nested in (`procedure Late; forward;`), which puts
/// it in scope ahead of its body (the fork's `declaredForward`, pascal-scope.ts:387-410). A header's parameters may
/// go on over four more lines; comments are blanked.
pub(crate) fn declared_forward(routine: &Node, line: u32, ctx: &dyn ResolutionContext) -> bool {
    let lines = file_lines(ctx, &routine.file_path).unwrap_or_default();
    let name = routine.name.to_lowercase();
    let column = usize::try_from(routine.start_column).unwrap_or(usize::MAX);
    let top = usize::try_from(line).unwrap_or(usize::MAX).min(lines.len());
    for i in (0..top).rev() {
        let Some(header) = header_re().captures(&lines[i]) else {
            continue;
        };
        let indent = header[1].encode_utf16().count();
        if indent < column {
            return false;
        }
        if indent != column || header[2].to_lowercase() != name {
            continue;
        }
        let mut text = blank_pascal_comments(&lines[i]);
        for next in lines.iter().skip(i + 1).take(PARAMETER_LINES) {
            if text.matches('(').count() <= text.matches(')').count() {
                break;
            }
            text.push(' ');
            text.push_str(&blank_pascal_comments(next));
        }
        if forward_re().is_match(&text) {
            return true;
        }
    }
    false
}
