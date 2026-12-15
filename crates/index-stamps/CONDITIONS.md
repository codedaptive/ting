# index-stamps

- Failure takes precedence over shortfall and counts all outcomes → tests/completion.rs::failure_overrides_a_shortfall_and_completion_counts_all_four_outcomes
- Skipped code, skipped data and ignored paths retain separate counts → tests/completion.rs::not_indexed_pairs_records_code_passed_over_data_passed_over_and_ignored_paths
- Empty scan skip tally → omit summary: tests/completion.rs::rank_skips
- More than five extensions → report five by count and then name, with the full total: tests/completion.rs::rank_skips
- Successful nonempty build → version stamps, digest and final state in one finish: tests/completion.rs::finish
- Empty build → omit version stamps and keep retired keys without scan counts: tests/completion.rs::finish
- Counts supplied → retire ignored paths and propagate finish failure: tests/completion.rs::finish
