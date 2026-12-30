use super::{
    explore_fallback_notes::EXPLORE_FALLBACK_NOTES, explore_pointer_line::explore_pointer_line,
    explore_summary::explore_summary, gather::ExploreGather, rank::RankedExplore,
    rendering::ExploreAllocation,
};
use ::search::search::js_length;

pub(crate) fn explore_epilogue_reserve(
    gather: &ExploreGather,
    ranked: &RankedExplore,
    allocation: &ExploreAllocation,
    focus_note: &str,
    held: &dyn Fn(&str) -> bool,
) -> usize {
    let summary_reserve = js_length(&explore_summary(gather, ranked, &[], focus_note, held))
        + if gather.pinned.is_empty() {
            0
        } else {
            js_length(&format!(
                " {} files pinned from the query.",
                gather.pinned.len()
            ))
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
    let epilogue_floor = js_length(EXPLORE_FALLBACK_NOTES[0][0])
        .max(js_length(EXPLORE_FALLBACK_NOTES[0][1]))
        + 2
        + cliff_floor
        + summary_reserve;
    epilogue_floor
}
