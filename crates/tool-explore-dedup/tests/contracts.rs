#[path = "cases/dedupe_range.rs"]
mod dedupe_range;
#[path = "cases/explore_dedup_requested.rs"]
mod explore_dedup_requested;
#[path = "cases/format_back_reference.rs"]
mod format_back_reference;
#[path = "cases/scope.rs"]
mod scope;
#[path = "cases/subtract_range.rs"]
mod subtract_range;
#[path = "cases/symbols_in_spans.rs"]
mod symbols_in_spans;

#[test]
fn empty_and_adjacent_ranges_coalesce_before_formatting() {
    use tool_explore_dedup::{format_spans, merge_ranges};
    use tool_explore_session::ExploreLineRange as Range;
    assert_eq!(format_spans(&merge_ranges(&[])), "");
    let ranges = [Range { start: 3, end: 4 }, Range { start: 1, end: 2 }, Range { start: 6, end: 6 }];
    assert_eq!(format_spans(&merge_ranges(&ranges)), "L1-4, L6");
}

#[test]
fn fingerprint_uses_utf16_length_and_all_source_bytes() {
    use tool_explore_dedup::file_fingerprint;
    assert!(file_fingerprint("").starts_with("0:"));
    assert_eq!(file_fingerprint("😀"), format!("2:{}", source_model::hash_content("😀")));
    assert_ne!(file_fingerprint("ab"), file_fingerprint("ba"));
}
