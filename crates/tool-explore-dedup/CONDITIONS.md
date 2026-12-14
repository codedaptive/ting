# tool-explore-dedup

- Only proven runs of at least eight lines are removed → tests/cases/dedupe_range.rs::only_proven_runs_of_at_least_eight_lines_are_removed
- Only the same path and nonempty matching fingerprint permit reuse → tests/cases/dedupe_range.rs::edits_and_unknown_fingerprints_always_reserve_the_source
- Opt-in trims JavaScript whitespace, ignores case and rejects absent or invalid settings → tests/cases/explore_dedup_requested.rs::the_thread_setting_decides_the_opt_in
- Whole and partial pointers name the actual source ranges → tests/cases/format_back_reference.rs::whole_and_partial_pointers_name_the_actual_source_ranges
- Long pointers cap names and spans without silent omissions → tests/cases/format_back_reference.rs::long_pointers_cap_names_and_spans_without_silent_omissions
- Overrides are thread local and restored when a body panics → tests/cases/scope.rs::overrides_are_thread_local_and_restored_when_a_body_panics
- Subtracting a full range through u32::MAX leaves no lines → tests/cases/subtract_range.rs::subtracts_at_u32_boundary_without_overflow
- Intersection keeps shared endpoints beyond the history cap → tests/cases/subtract_range.rs::intersection_keeps_shared_endpoints_beyond_the_history_cap
- Names only overlapping definitions once in input order → tests/cases/symbols_in_spans.rs::names_only_overlapping_definitions_once_in_input_order
- Empty and adjacent ranges coalesce before formatting → tests/contracts.rs::empty_and_adjacent_ranges_coalesce_before_formatting
- Fingerprint uses UTF-16 length and all source bytes → tests/contracts.rs::fingerprint_uses_utf16_length_and_all_source_bytes
