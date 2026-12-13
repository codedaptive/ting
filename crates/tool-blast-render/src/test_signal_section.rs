//! `test_signal_section`: the markdown report's collapsed per-area test signal.

use super::plural::plural;
use super::test_glyph::test_glyph;
use tool_blast_radius::{Area, AreaTests};

/// Unreached seed names listed per area in the test signal before a "…N more".
const MAX_UNREACHED_LISTED: usize = 8;

/// The collapsed test-signal section of the fork's `detailSections` (render.ts:173-201): a summary counting the
/// areas per state, the note on what "reached" means, then one line per area of `areas` (and its unreached seed
/// names, up to MAX_UNREACHED_LISTED).
pub(crate) fn test_signal_section(areas: &[Area]) -> Vec<String> {
    let states: Vec<String> = [
        AreaTests::Changed,
        AreaTests::Stale,
        AreaTests::Untested,
        AreaTests::Na,
    ]
    .into_iter()
    .map(|t| (areas.iter().filter(|a| a.tests == t).count(), test_glyph(t)))
    .filter(|(n, _)| *n > 0)
    .map(|(n, glyph)| format!("{n} {glyph}"))
    .collect();
    let mut out = vec![
        "<details>".to_string(),
        format!("<summary><strong>Test signal</strong> per changed area — {}</summary>", states.join(" · ")),
        String::new(),
        "_Reached = a node under a test path has a resolved edge into the changed symbol. It undercounts anything called indirectly — through a CLI, a spawned process or a dynamic import — so read a low ratio as “look here”, never as a coverage gate._".to_string(),
        String::new(),
    ];
    for a in areas {
        out.push(format!(
            "- {} **{}** — {}",
            test_glyph(a.tests),
            a.label,
            bits(a).join(" · ")
        ));
        if !a.unreached.is_empty() {
            let names: Vec<String> = a
                .unreached
                .iter()
                .take(MAX_UNREACHED_LISTED)
                .map(|n| format!("`{n}`"))
                .collect();
            let more = if a.unreached.len() > MAX_UNREACHED_LISTED {
                format!(", …{} more", a.unreached.len() - MAX_UNREACHED_LISTED)
            } else {
                String::new()
            };
            out.push(format!("  - not reached: {}{more}", names.join(", ")));
        }
    }
    out.push(String::new());
    out.push("</details>".to_string());
    out
}

/// What one area's line says: its reach ratio, then its test files or why it has none.
fn bits(a: &Area) -> Vec<String> {
    let mut bits = Vec::new();
    if a.behavioural > 0 {
        bits.push(format!("{} of {} reached", a.reached, a.behavioural));
    }
    if !a.changed_test_files.is_empty() {
        let files: Vec<String> = a
            .changed_test_files
            .iter()
            .map(|f| format!("`{f}`"))
            .collect();
        bits.push(format!(
            "{} changed here: {}",
            plural(a.changed_test_files.len(), "test file"),
            files.join(", ")
        ));
    } else if !a.test_files.is_empty() {
        let verb = if a.test_files.len() == 1 {
            "reaches"
        } else {
            "reach"
        };
        bits.push(format!(
            "{} {verb} it, none changed here",
            plural(a.test_files.len(), "test file")
        ));
    } else if a.behavioural > 0 {
        bits.push("no test file reaches it".to_string());
    } else {
        bits.push("no function, method, class or component changed here".to_string());
    }
    bits
}
