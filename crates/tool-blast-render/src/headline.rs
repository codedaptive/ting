//! `headline`: the markdown report's opening sentence.

use super::plural::depth_label;
use super::plural::plural;
use tool_blast_radius::BlastReport;

/// The fork's `headline` (render.ts:102-113): how many areas changed and how many can be affected, given the
/// report's `symbols` dependents in its modules. With none, it says nothing depends on the diff, or, under a
/// focus with dependents outside it, that nothing inside the focus does.
pub(crate) fn headline(r: &BlastReport, symbols: usize) -> String {
    let areas = plural(r.areas.len(), "area");
    match &r.outside_focus {
        Some(outside) if symbols == 0 && outside.count > 0 => format!(
            "**Nothing inside this session's focus ({}) depends on it.** {areas} changed; {} outside it, listed under Outside focus.",
            outside.dirs,
            plural(outside.count, "dependent symbol")
        ),
        _ if symbols == 0 => format!(
            "**Nothing outside this diff depends on it.** {areas} changed; no indexed dependents at {}.",
            depth_label(r.depth)
        ),
        _ => format!(
            "**{areas} changed → {} can be affected.** {}, {}.",
            plural(r.modules.len(), "area"),
            plural(symbols, "dependent symbol"),
            depth_label(r.depth)
        ),
    }
}
