# cli-nav-snapshot

- Clean fresh JSON matches golden: tests/cases/format_checkpoint_json_tests.rs::clean_fresh_json_matches_golden
- Dirty checkpoints preserve nulls and escape head and pending paths: tests/cases/format_checkpoint_json_tests.rs::dirty_checkpoints_preserve_nulls_and_escape_head_and_pending_paths
- Index state is the last key one entry per layer top first: tests/cases/format_checkpoint_json_tests.rs::index_state_is_the_last_key_one_entry_per_layer_top_first
- Completeness precedes index state only from an unfinished or unrecorded index: tests/cases/format_checkpoint_json_tests.rs::completeness_precedes_index_state_only_from_an_unfinished_or_unrecorded_index
- Print checkpoint ends with the index state: tests/cases/print_checkpoint_tests.rs::print_checkpoint_ends_with_the_index_state
- An unsettled read is not fresh: tests/cases/print_checkpoint_tests.rs::an_unsettled_read_is_not_fresh
- Print checkpoint text gives incomplete index alone from an unfinished index: tests/cases/print_checkpoint_tests.rs::print_checkpoint_text_gives_incomplete_index_alone_from_an_unfinished_index
