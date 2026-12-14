//! Carry-forward, payable displacement guard and named-file spare extension in the fork's units.
use crate::{
    owed_file_reservations, reservation_guarantee, section_overhead, ExploreAllocation, FileBudget,
    RenderLedger, ALLOCATION_POLICY,
};
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_rank::ExploreFileGroup;
pub fn file_render_budget(
    budget: ExploreOutputBudget,
    files: &[ExploreFileGroup],
    allocation: &ExploreAllocation,
    ledger: &RenderLedger,
    index: usize,
    reserved: usize,
) -> FileBudget {
    let f = &files[index];
    let valve = (budget.max_output_chars as f64 * ALLOCATION_POLICY.max_share).round() as usize;
    let guaranteed = reservation_guarantee(f, reserved, budget);
    let slack = ledger.reserved_so_far.saturating_sub(ledger.source_spent);
    let rule = (guaranteed + slack).min(guaranteed.max(valve));
    let overhead = section_overhead(budget, f);
    let headroom = ledger.render_ceiling.saturating_sub(ledger.total_chars).saturating_sub(overhead);
    let owed = owed_file_reservations(budget, files, allocation, index, Some(headroom.saturating_sub(guaranteed)));
    let funded = guaranteed.min(headroom).max(headroom.saturating_sub(owed));
    let mut allowance = rule;
    if f.meta.named || f.meta.pinned {
        let spare = budget
            .max_output_chars
            .saturating_sub(ledger.total_chars)
            .saturating_sub(overhead)
            .saturating_sub(owed_file_reservations(budget, files, allocation, index, None));
        allowance = allowance.max((reserved + slack).min(spare));
    }
    let so_far = ledger.reserved_so_far + guaranteed;
    let owed_below = ledger.reserved_total.saturating_sub(so_far);
    let overshoot = (budget.max_output_chars as f64 * ALLOCATION_POLICY.whole_file_buy_overshoot_fraction)
        .round() as usize;
    FileBudget {
        reserved,
        allowance,
        rule_allowance: rule,
        funded,
        remaining_render: ledger.render_ceiling.saturating_sub(ledger.total_chars),
        source_limit: (ledger.reserved_total + overshoot)
            .saturating_sub(ledger.source_spent)
            .saturating_sub(owed_below),
    }
}
