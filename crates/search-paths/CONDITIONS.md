# search-paths

- Indexed spans are removed once in appearance order → tests/explore.rs::indexed_spans_are_removed_once_in_appearance_order
- Kebab stems resolve but unmatched prose survives verbatim → tests/explore.rs::kebab_stems_resolve_but_unmatched_prose_survives_verbatim
- Explicit paths get first choice of the pin budget → tests/explore.rs::explicit_paths_get_first_choice_of_the_pin_budget
- Missing and over budget paths are reported up to four → tests/explore.rs::missing_and_over_budget_paths_are_reported_up_to_four
- Dotless missing paths need disk evidence → tests/explore.rs::dotless_missing_paths_need_disk_evidence
- Named symbols narrow before the cap and expose set aside files → tests/explore.rs::named_symbols_narrow_before_the_cap_and_expose_set_aside_files
- Multiple matches have no anchor and unique paths need no lookup → tests/explore.rs::multiple_matches_have_no_anchor_and_unique_paths_need_no_lookup
- Suffixes and prose ranges bind to their files and deduplicate → tests/explore.rs::suffixes_and_prose_ranges_bind_to_their_files_and_deduplicate
- The gate recognizes separators extensions and bounded kebab words → tests/gate.rs::the_gate_recognizes_separators_extensions_and_bounded_kebab_words
