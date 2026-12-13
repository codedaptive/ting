//! `markdown_report`: a blast report as a PR-comment markdown body.

use super::caveat_lines::caveat_lines;
use super::plural::depth_label;
use super::detail_sections::detail_sections;
use super::headline::headline;
use super::impact_table::impact_table;
use super::plural::outside_focus_heading;
use super::plural::plural;
use super::symbol_list::symbol_list;
use super::test_headline::test_headline;
use tool_blast_radius::BlastReport;
use shared::PROGRAM_NAME;

/// The fork's `markdownReport` (render.ts:69-100): the PR-comment body, headed `### blast radius`: the headline,
/// the test line, the impact table, then the collapsed sections; under a focus with dependents outside it, an
/// uncollapsed `## Outside focus (N)` section; then the caveat lines and a footer naming the program's `blast` command
/// (`<PROGRAM_NAME> blast`).
///
/// Under a session focus `modules` holds only the dependents inside it, so the headline, the table and the "All
/// N dependent symbols" list count those alone; the test signal and the test-suite sections are not split. A
/// dependent marked questionable says so on its line, and one caveat line counts the marked dependents.
pub fn markdown_report(r: &BlastReport) -> String {
    let symbols: usize = r.modules.iter().map(|m| m.symbols.len()).sum();
    let mut out = vec![
        "### blast radius".to_string(),
        String::new(),
        headline(r, symbols),
    ];
    out.extend(test_headline(r));
    if symbols > 0 {
        out.push(String::new());
        out.extend(impact_table(r));
    }
    out.push(String::new());
    out.extend(detail_sections(r, symbols));
    if let Some(outside) = r.outside_focus.as_ref().filter(|o| o.count > 0) {
        out.push(String::new());
        out.push(outside_focus_heading(outside.count));
        out.push(String::new());
        out.extend(symbol_list(&outside.modules, outside.count));
        // symbol_list ends each module with a blank line; the one below separates the next block.
        out.pop();
    }
    let caveats = caveat_lines(r);
    if !caveats.is_empty() {
        out.push(String::new());
        out.extend(caveats);
    }
    out.push(String::new());
    out.push(format!(
        "<sub>`{PROGRAM_NAME} blast` · {} · {} · {}</sub>",
        r.basis,
        depth_label(r.depth),
        plural(r.changed.len(), "changed file")
    ));
    out.join("\n") + "\n"
}
