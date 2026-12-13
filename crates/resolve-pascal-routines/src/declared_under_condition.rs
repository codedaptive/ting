//! `declared_under_condition`: whether a Pascal declaration sits in a conditional-compilation block.

use resolve_base_model::context::{file_lines, ResolutionContext};
use shared_text::utf16_prefix;
use shared_model::Node;

use crate::line_text::line_text;

/// Whether the node starts inside an `{$IFDEF}`, `{$IFNDEF}`, `{$IFOPT}` or `{$IF}` block (or its `{$ELSE}`): the
/// depth the file's directives reach over the lines above the node's, then over its own line before its start column
/// (counted in UTF-16 units, as the fork counts it), is above 0 (the fork's `declaredUnderCondition` and
/// `conditionDepthAfter`, pascal-scope.ts:247-275). The fork keeps each file's depths per line; the port reads them
/// again on each call, which it makes only for a unit-level declaration of a System built-in's name.
pub fn declared_under_condition(node: &Node, ctx: &dyn ResolutionContext) -> bool {
    let lines = file_lines(ctx, &node.file_path).unwrap_or_default();
    let above = usize::try_from(node.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    let depth = lines.iter().take(above).fold(0, |depth, text| depth_after(text, depth));
    let line = line_text(&lines, node.start_line);
    depth_after(utf16_prefix(line, usize::try_from(node.start_column).unwrap_or(usize::MAX)), depth) > 0
}

/// The depth after `text`'s directives, case-insensitive: `{$IFDEF X}`, `{$IFNDEF X}`, `{$IFOPT X}` and `{$IF X}`
/// open a block, `{$ENDIF}` and `{$IFEND}` close one, never below 0; any other directive leaves it.
fn depth_after(text: &str, depth: usize) -> usize {
    text.split("{$").skip(1).fold(depth, |depth, rest| {
        let word = &rest[..rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())];
        match word.to_ascii_lowercase().as_str() {
            "endif" | "ifend" => depth.saturating_sub(1),
            "ifdef" | "ifndef" | "ifopt" | "if" => depth + 1,
            _ => depth,
        }
    })
}
