//! A named file's share above the safety valve is funded only from spare room, never promised twice.
use crate::ALLOCATION_POLICY;
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_rank::ExploreFileGroup;
pub fn reservation_guarantee(group: &ExploreFileGroup, reserved: usize, budget: ExploreOutputBudget) -> usize {
    if group.meta.named || group.meta.pinned {
        reserved.min((budget.max_output_chars as f64 * ALLOCATION_POLICY.max_share).round() as usize)
    } else {
        reserved
    }
}
