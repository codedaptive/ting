use crate::explore_fallback_notes::EXPLORE_FALLBACK_NOTES;
use crate::explore_pointer_line::explore_pointer_line;
use crate::explore_summary::explore_summary;
use search::search::js_length;
use tool_explore_budget::ExploreAllocation;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::RankedExplore;

pub fn explore_epilogue_reserve(
    gather: &ExploreGather,
    ranked: &RankedExplore,
    allocation: &ExploreAllocation,
    focus_note: &str,
) -> usize {
    let summary_reserve = js_length(&explore_summary(&gather, &ranked, &[], &focus_note))
        + if gather.pinned.is_empty() {
            0
        } else {
            js_length(&format!(" {} files pinned from the query.", gather.pinned.len()))
        };
    let cliff_floor = ranked
        .files
        .iter()
        .filter(|f| allocation.cliffed.contains(&f.path))
        .take(10)
        .map(|f| js_length(&explore_pointer_line(f)) + 1)
        .sum::<usize>()
        + if allocation.cliffed.is_empty() {
            0
        } else {
            js_length("**Not shown above — explore these names for their source**") + 2
        };
    let epilogue_floor = js_length(EXPLORE_FALLBACK_NOTES[0][0]).max(js_length(EXPLORE_FALLBACK_NOTES[0][1]))
        + 2
        + cliff_floor
        + summary_reserve;
    epilogue_floor
}
