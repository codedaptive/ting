//! Hold the payable prefix of lower-ranked promises, or their full cost when testing named-file spare room.
use crate::{reservation_guarantee, section_overhead, ExploreAllocation, ALLOCATION_POLICY};
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_rank::ExploreFileGroup;
pub(crate) fn owed_file_reservations(
    budget: ExploreOutputBudget,
    files: &[ExploreFileGroup],
    allocation: &ExploreAllocation,
    index: usize,
    budget_left: Option<usize>,
) -> usize {
    let mut held = 0usize;
    for f in files.iter().skip(index + 1) {
        let Some(reserved) = allocation.reserved(&f.path) else {
            continue;
        };
        let overhead = section_overhead(budget, f);
        let need = reservation_guarantee(f, reserved, budget) + overhead;
        if let Some(left) = budget_left {
            if held.saturating_add(need) > left {
                let partial = left.saturating_sub(held);
                if partial >= ALLOCATION_POLICY.min_chars + overhead {
                    held += partial;
                }
                break;
            }
        }
        held = held.saturating_add(need);
    }
    held
}
