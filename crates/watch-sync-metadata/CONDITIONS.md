# Conditions

- matching size and nonzero time → current: tests/metadata.rs::only_matching_sizes_and_whole_millisecond_timestamps_are_current
- size differs → changed: tests/metadata.rs::only_matching_sizes_and_whole_millisecond_timestamps_are_current
- time differs → changed: tests/metadata.rs::only_matching_sizes_and_whole_millisecond_timestamps_are_current
- stat missing → changed: tests/metadata.rs::a_missing_file_an_untracked_one_or_no_time_is_never_current
- record missing → changed: tests/metadata.rs::a_missing_file_an_untracked_one_or_no_time_is_never_current
- zero timestamp → changed: tests/metadata.rs::a_missing_file_an_untracked_one_or_no_time_is_never_current
- lookup uses relative path and stat uses full path: tests/metadata.rs::guard_observes_source_metadata
- matching source → current: tests/metadata.rs::guard_observes_source_metadata
- directory or missing source → changed: tests/metadata.rs::guard_observes_source_metadata
- same size but newer source → changed: tests/metadata.rs::guard_observes_source_metadata
