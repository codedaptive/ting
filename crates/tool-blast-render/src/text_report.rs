//! `text_report`: a blast report for the terminal.

use super::caveat_lines::caveat_lines;
use super::plural::depth_label;
use super::plural::outside_focus_heading;
use super::plural::plural;
use super::test_glyph::test_glyph;
use super::text_modules::text_modules;
use tool_blast_radius::BlastReport;
use std::collections::BTreeSet;

/// The fork's `textReport` (render.ts:291-320): the terminal report, with the markdown's content but without
/// the table and the collapsed sections: a summary, one line per changed area with its test signal, the module
/// blocks, under a focus the `## Outside focus (N)` blocks (the one markdown token it keeps), a count of the test
/// suites, and the caveats with the text-presentation warning sign. It ends with exactly one newline.
pub fn text_report(r: &BlastReport) -> String {
    let symbols: usize = r.modules.iter().map(|m| m.symbols.len()).sum();
    let mut lines = vec![
        format!("blast radius — {} ({})", r.basis, depth_label(r.depth)),
        format!(
            "  changed: {} in {}, {}",
            plural(r.changed.len(), "file"),
            plural(r.areas.len(), "area"),
            plural(r.seeds.len(), "seed symbol")
        ),
        format!(
            "  impacted: {} in {}",
            plural(symbols, "symbol"),
            plural(r.modules.len(), "area")
        ),
        String::new(),
    ];
    for a in &r.areas {
        lines.push(format!(
            "{} {} — {}, {}/{} reached by a test",
            test_glyph(a.tests),
            a.label,
            plural(a.files.len(), "changed file"),
            a.reached,
            a.behavioural
        ));
    }
    if !r.areas.is_empty() {
        lines.push(String::new());
    }
    lines.extend(text_modules(&r.modules));
    let outside = r.outside_focus.as_ref().filter(|o| o.count > 0);
    if symbols == 0 {
        lines.push(outside.map_or_else(
            || "no indexed dependents outside the changed files themselves".to_string(),
            |o| {
                format!(
                    "no indexed dependents inside this session's focus ({})",
                    o.dirs
                )
            },
        ));
        lines.push(String::new());
    }
    if let Some(o) = outside {
        lines.push(outside_focus_heading(o.count));
        lines.push(String::new());
        lines.extend(text_modules(&o.modules));
    }
    if !r.test_modules.is_empty() {
        let files: BTreeSet<&String> = r.test_modules.iter().flat_map(|m| &m.files).collect();
        let verb = if files.len() == 1 {
            "references"
        } else {
            "reference"
        };
        lines.push(format!(
            "{} also {verb} this code (not listed)",
            plural(files.len(), "test suite")
        ));
        lines.push(String::new());
    }
    // Print caveats with the text-presentation sign (no emoji selector) in a terminal.
    for line in caveat_lines(r) {
        lines.push(line.replacen("⚠\u{fe0f} ", "⚠ ", 1));
        lines.push(String::new());
    }
    let text = lines.join("\n");
    let body = text.trim_end_matches('\n');
    if body.len() < text.len() {
        format!("{body}\n")
    } else {
        text
    }
}
