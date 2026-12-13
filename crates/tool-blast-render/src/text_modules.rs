//! `text_modules`: the text report's module blocks.

use super::plural::plural;
use tool_blast_radius::Module;

/// Symbols listed per module in the text report before a "…N more" line.
const MAX_TEXT_SYMBOLS: usize = 25;

/// The fork's `textModules` (render.ts:276-288): a header and up to MAX_TEXT_SYMBOLS dependents per module, a
/// blank line after every block.
pub(crate) fn text_modules(modules: &[Module]) -> Vec<String> {
    let mut lines = Vec::new();
    for m in modules {
        lines.push(format!(
            "{} — {} in {}",
            m.label,
            plural(m.symbols.len(), "symbol"),
            plural(m.files.len(), "file")
        ));
        for s in m.symbols.iter().take(MAX_TEXT_SYMBOLS) {
            let marked = if s.questionable {
                " [questionable]"
            } else {
                ""
            };
            lines.push(format!(
                "  {} ← {} ({}:{}) [depth {}]{marked}",
                s.relation, s.node.name, s.node.path, s.node.span, s.depth
            ));
        }
        if m.symbols.len() > MAX_TEXT_SYMBOLS {
            lines.push(format!(
                "  …{}",
                plural(m.symbols.len() - MAX_TEXT_SYMBOLS, "more symbol")
            ));
        }
        lines.push(String::new());
    }
    lines
}
