//! A wholly back-referenced answer restores its highest-ranked source while the inline ceiling can pay for it.
use crate::section_text;
use search::search::js_length;
use tool_explore_budget::RenderLedger;
pub(crate) fn restore_suppressed_source(ledger: &mut RenderLedger) {
    if ledger.new_source_chars > 0 {
        return;
    }
    let Some(at) =
        ledger.sections.iter().position(|s| s.body.is_empty() && !s.covered.is_empty() && !s.full_body.is_empty())
    else {
        return;
    };
    let section = &ledger.sections[at];
    let cost = js_length(&section.full_body);
    let before = js_length(&section_text(section));
    let after = js_length(&section.header) + cost + section.language.len() + 11;
    let total = ledger.total_chars.saturating_sub(before).saturating_add(after);
    if total > ledger.render_ceiling {
        return;
    }
    let s = &mut ledger.sections[at];
    s.body = s.full_body.clone();
    s.pointer.clear();
    s.covered.clear();
    s.ranges = s.full_proof_ranges.clone();
    s.delivered_ranges = s.full_ranges.clone();
    s.dedup_saved_chars = 0;
    s.mode = "clusters".into();
    s.clipped = false;
    ledger.total_chars = total;
    ledger.source_spent += cost;
    ledger.new_source_chars += cost;
    ledger.files_included += 1;
}
