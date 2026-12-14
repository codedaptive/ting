# Graph values

- GraphError::fmt preserves backend, busy, row and unreadable diagnostics → tests/values.rs::diagnostics_retain_context

## Keys and filters
- EdgeKey::from keeps absent and zero coordinates distinct → tests/keys.rs::keys_only_include_identity_columns
- EdgeKey::from ignores metadata and provenance → tests/keys.rs::keys_only_include_identity_columns
- ReferenceKey::from ignores candidates, path, language and row id → tests/keys.rs::keys_only_include_identity_columns
- ReferenceKey::from distinguishes columns → tests/keys.rs::keys_only_include_identity_columns
- NameSubstringOptions::default allows all kinds, languages and prefixes with limit 30 → tests/keys.rs::default_search_is_unfiltered
- EdgeKey::from copies source, target, kind, line and column → tests/keys.rs::keys_only_include_identity_columns
- ReferenceKey::from keeps the source, name, kind, maximum line and zero column → tests/keys.rs::keys_only_include_identity_columns

## File health
- is_no_extractor accepts a zero-node marker even with lower priority warnings → tests/health.rs::higher_priority_diagnostics_win
- is_no_extractor excludes parse and grammar failures → tests/health.rs::higher_priority_diagnostics_win
- is_no_extractor rejects a file with a node → tests/health.rs::only_fallback_can_keep_nodes
- is_no_extractor rejects absent, empty and unrelated errors → tests/health.rs::unrelated_or_absent_diagnostics_do_not_count
- is_fallback_only accepts a fallback marker with zero nodes even alongside a size warning → tests/health.rs::higher_priority_diagnostics_win
- is_fallback_only excludes unsupported files → tests/health.rs::higher_priority_diagnostics_win
- is_fallback_only excludes parse and grammar failures → tests/health.rs::higher_priority_diagnostics_win
- is_fallback_only accepts a file with nodes unless parsing failed → tests/health.rs::only_fallback_can_keep_nodes
- is_fallback_only rejects absent, empty and unrelated errors → tests/health.rs::unrelated_or_absent_diagnostics_do_not_count
- is_size_exceeded accepts a size marker with zero nodes → tests/health.rs::higher_priority_diagnostics_win
- is_size_exceeded excludes parse and grammar failures → tests/health.rs::higher_priority_diagnostics_win
- is_size_exceeded excludes fallback and unsupported files → tests/health.rs::higher_priority_diagnostics_win
- is_size_exceeded rejects a file with a node → tests/health.rs::only_fallback_can_keep_nodes
- is_size_exceeded rejects absent, empty and unrelated errors → tests/health.rs::unrelated_or_absent_diagnostics_do_not_count
- extension_key ignores empty names and dots in directories → tests/health.rs::extension_uses_the_last_filename_component
- extension_key omits lone dotfiles and empty suffixes → tests/health.rs::extension_uses_the_last_filename_component
- extension_key uses the last suffix and folds only ASCII → tests/health.rs::extension_uses_the_last_filename_component
- tally_by_extension returns an empty map for no files → tests/health.rs::extension_tally_counts_each_record
- tally_by_extension combines case variants and skips files without a suffix → tests/health.rs::extension_tally_counts_each_record

## Layer identity
- LayerId::new and path preserve an empty path → tests/values.rs::identity_keeps_the_supplied_path
- LayerId::new and path preserve relative components without canonicalizing → tests/values.rs::identity_keeps_the_supplied_path
- LayerId::new and path preserve absolute paths → tests/values.rs::identity_keeps_the_supplied_path

## Search
- useful_file keeps ordinary source → tests/search.rs::useful_paths
- useful_file excludes indexed generated content even with ordinary names → tests/search.rs::useful_paths
- useful_file excludes generated names even without an indexed flag → tests/search.rs::useful_paths
- useful_file excludes tests and examples → tests/search.rs::useful_paths
- useful_file excludes singular __test__ directories regardless of case but keeps that basename → tests/search.rs::useful_paths
- dominant_file returns None without candidates → tests/search.rs::winner_and_runner_up
- dominant_file rejects a winner with nineteen internal edges → tests/search.rs::winner_and_runner_up
- dominant_file accepts twenty and uses zero for no runner-up → tests/search.rs::winner_and_runner_up
- dominant_file reports the second count below the floor and ignores later counts → tests/search.rs::winner_and_runner_up
- node_search_tokens keeps duplicate tokens in column order without joining adjacent columns → tests/search.rs::search_columns_are_separate
- node_search_tokens skips missing optional text and ignores file paths → tests/search.rs::search_columns_are_separate
- node_search_tokens includes documentation before signature tokens → tests/search.rs::search_columns_are_separate

## Reopening references
- receiver_name accepts ASCII letters, underscores and dollar signs with later digits → tests/retry.rs::ascii_receivers
- receiver_name excludes empty names and leading digits → tests/retry.rs::ascii_receivers
- receiver_name excludes non-ASCII names, paths, dotted names and module keys → tests/retry.rs::ascii_receivers
- retryable_ids selects nothing for empty groups or zero ceilings → tests/retry.rs::independent_limits
- retryable_ids combines tail and member populations and accepts equality → tests/retry.rs::independent_limits
- retryable_ids limits whole names independently → tests/retry.rs::independent_limits
- retryable_ids applies the separate module ceiling and deduplicates ids → tests/retry.rs::independent_limits

- ReadOnly preserves the builder instruction → tests/values.rs::index_diagnostics_are_exact
- ReservedPin lists the permitted pin writers → tests/values.rs::index_diagnostics_are_exact
- StaleLayer names the file, pin and current revision and requests a rebuild → tests/values.rs::index_diagnostics_are_exact
- A missing pin names the current base revision and requests a rebuild → tests/values.rs::index_diagnostics_are_exact
- An empty stack has no recorded job → tests/values.rs::completion_folds_the_whole_stack
- Every layer complete means complete → tests/values.rs::completion_folds_the_whole_stack
- An unrecorded job wins over complete → tests/values.rs::completion_folds_the_whole_stack
- Any incomplete layer wins in either order → tests/values.rs::completion_folds_the_whole_stack

- The borrowed-index notice names both worktrees and the program on one line → tests/worktree.rs::notice_names_both_trees_and_the_fix_on_one_line

- The default directory is .ccting → tests/values.rs::index_values
- The read budget is three attempts → tests/values.rs::index_values
- Walk counts retain the four persisted key spellings → tests/values.rs::index_values
