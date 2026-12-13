# File health queries

[Graph data](../graph-data/CONDITIONS.md) owns the predicates, extension keys and tally.
The [graph contracts](../graph-api/CONDITIONS.md) cover the public reads for both SQLite handles.

- failed_parse_count includes a parse failure with overlapping warnings → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- no_extractor_count excludes parse failures and takes priority over fallback → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- fallback_only_count counts repeated markers once even with nodes → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- fallback_only_counts_by_extension omits extensionless records and folds case → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- size_exceeded_paths excludes all higher priority categories → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order

- merge_extension_counts preserves existing entries with an empty input → tests/diagnostics.rs::extension_counts_merge_without_losing_either_side
- merge_extension_counts sums overlapping keys and inserts missing keys → tests/diagnostics.rs::extension_counts_merge_without_losing_either_side
- counts counts pending references without requiring a target → ../store/tests/contract.rs::count_reads
- node_kind_counts follows enum order → ../store/tests/contract.rs::count_reads
- edge_kind_counts omits empty kinds → ../store/tests/contract.rs::count_reads
- file_language_counts includes only stored languages → ../store/tests/contract.rs::count_reads
- parsed_file_counts distinguishes lone file nodes and lone symbols → ../store/tests/contract.rs::count_reads
- value_counts keeps populated values in input order → ../store/tests/contract.rs::count_reads
- no_extractor_counts_by_extension skips extensionless files → ../store/tests/contract.rs::file_reads
- missing_symbols_count applies the path restriction → ../store/tests/contract.rs::failed_parse_count_at
- no_extractor_rows filters paths before decoding → ../store/tests/contract.rs::failed_parse_count_at
- fallback_only_rows counts a selected path only once → ../store/tests/contract.rs::failed_parse_count_at
