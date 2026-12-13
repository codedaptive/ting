//! `detail_sections`: the markdown report's collapsed sections.

use super::plural::plural;
use super::symbol_list::symbol_list;
use super::test_signal_section::test_signal_section;
use super::test_suite_section::test_suite_section;
use tool_blast_radius::BlastReport;

/// The fork's `detailSections` (render.ts:164-217): the collapsed sections, each present only when it has
/// content: every one of the report's `symbols` dependent symbols, the per-area test signal, and the test
/// suites. The blank line after each `</summary>` is required for GitHub to render markdown inside a details
/// block.
pub(crate) fn detail_sections(r: &BlastReport, symbols: usize) -> Vec<String> {
    let mut out = Vec::new();
    if symbols > 0 {
        out.push("<details>".to_string());
        out.push(format!(
            "<summary><strong>All {}</strong>, grouped by area</summary>",
            plural(symbols, "dependent symbol")
        ));
        out.push(String::new());
        out.extend(symbol_list(&r.modules, symbols));
        out.push("</details>".to_string());
    }
    if !r.areas.is_empty() {
        out.extend(test_signal_section(&r.areas));
    }
    if !r.test_modules.is_empty() {
        out.extend(test_suite_section(&r.test_modules));
    }
    out
}
