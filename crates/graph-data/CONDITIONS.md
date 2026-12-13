# Graph values

- GraphError::fmt preserves backend, busy, row and unreadable diagnostics → tests/values.rs::diagnostics_retain_context
- GraphError::fmt identifies read-only and protected pin failures → tests/values.rs::diagnostics_retain_context
- GraphError::fmt includes the stale layer, its pin and current revision → tests/values.rs::diagnostics_retain_context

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
