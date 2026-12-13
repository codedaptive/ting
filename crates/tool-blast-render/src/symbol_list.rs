//! `symbol_list`: the markdown list of dependent symbols, grouped by module.

use super::plural::plural;
use tool_blast_radius::Module;

/// Symbols listed in the collapsed list of every dependent.
const MAX_SYMBOLS_LISTED: usize = 60;

/// The fork's `symbolList` (render.ts:225-249): every dependent symbol of `modules` (`total` of them), grouped
/// by module, up to MAX_SYMBOLS_LISTED rows, then a count of the rows left out. Each module's block ends with a
/// blank line. Both the in-focus list and the "Outside focus" section use it, each with its own cap.
pub(crate) fn symbol_list(modules: &[Module], total: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut listed = 0;
    for m in modules {
        out.push(format!(
            "**{}** — {} in {}",
            m.label,
            plural(m.symbols.len(), "symbol"),
            plural(m.files.len(), "file")
        ));
        out.push(String::new());
        for s in m.symbols.iter().take(MAX_SYMBOLS_LISTED - listed) {
            let marked = if s.questionable { ", questionable" } else { "" };
            out.push(format!(
                "- `{}:{}` — {} ({}, depth {}{marked})",
                s.node.path, s.node.span, s.node.name, s.relation, s.depth
            ));
            listed += 1;
        }
        out.push(String::new());
        if listed >= MAX_SYMBOLS_LISTED {
            // `listed` counts printed rows only, so `total - listed` is the rows not printed. This avoids an
            // off-by-one when the cap falls inside an area's list and avoids printing "…0 further symbols" when
            // exactly 60 rows are listed.
            if total > listed {
                out.push(format!(
                    "…{} not listed.",
                    plural(total - listed, "further symbol")
                ));
                out.push(String::new());
            }
            break;
        }
    }
    out
}
