# File health queries

[Graph data](../graph-data/CONDITIONS.md) owns the predicates, extension keys and tally.
The [graph contracts](../graph-api/CONDITIONS.md) cover the public reads for both SQLite handles.

- failed_parse_count includes a parse failure with overlapping warnings → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- no_extractor_count excludes parse failures and takes priority over fallback → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- fallback_only_count counts repeated markers once even with nodes → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- fallback_only_counts_by_extension omits extensionless records and folds case → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
- size_exceeded_paths excludes all higher priority categories → tests/diagnostics.rs::overlapping_diagnostics_count_once_in_priority_order
