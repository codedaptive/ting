// codechi:test rit
use super::explore_epilogue_reserve::explore_epilogue_reserve;
use super::explore_fallback_notes::EXPLORE_FALLBACK_NOTES;
use super::explore_pointer_line::explore_pointer_line;
use super::explore_summary::explore_summary;
use super::explore_test_fixture::{gather, ranked};
use super::rendering::ExploreAllocation;
use ::search::search::js_length;

const CLIFF_HEADER: &str = "**Not shown above — explore these names for their source**";

/// The longer fallback note of the first variant, plus the blank-line gap after it.
fn note_floor() -> usize {
    js_length(EXPLORE_FALLBACK_NOTES[0][0]).max(js_length(EXPLORE_FALLBACK_NOTES[0][1])) + 2
}

#[test]
fn with_nothing_pinned_or_cliffed_the_reserve_is_the_note_floor_and_the_summary() {
    let (g, r) = (gather(), ranked());
    let summary = js_length(&explore_summary(&g, &r, &[], ""));
    assert_eq!(
        explore_epilogue_reserve(&g, &r, &ExploreAllocation::default(), ""),
        note_floor() + summary
    );
}

#[test]
fn a_pinned_query_file_adds_its_pinned_sentence_to_the_summary_reserve() {
    let (mut g, r) = (gather(), ranked());
    g.pinned = vec!["src/a.ts".into()];
    let summary = js_length(&explore_summary(&g, &r, &[], ""));
    let sentence = js_length(" 1 files pinned from the query.");
    assert_eq!(
        explore_epilogue_reserve(&g, &r, &ExploreAllocation::default(), ""),
        note_floor() + summary + sentence
    );
}

#[test]
fn a_cliffed_file_reserves_its_pointer_line_and_the_cliff_header() {
    let (g, r) = (gather(), ranked());
    let allocation = ExploreAllocation {
        cliffed: vec!["src/a.ts".into()],
        ..Default::default()
    };
    let summary = js_length(&explore_summary(&g, &r, &[], ""));
    let pointer = js_length(&explore_pointer_line(&r.files[0])) + 1;
    let header = js_length(CLIFF_HEADER) + 2;
    assert_eq!(
        explore_epilogue_reserve(&g, &r, &allocation, ""),
        note_floor() + pointer + header + summary
    );
}
