# tool-support-xiu

- Byte range matches the symbol contract → tests/cases/byte_range.rs::byte_range_matches_the_symbol_contract
- Ambiguity preserves order and staleness but never returns source → tests/cases/disambiguation.rs::ambiguity_preserves_order_and_staleness_but_never_returns_source
- A miss keeps only the spelling hint from the lookup note → tests/cases/disambiguation.rs::a_miss_keeps_only_the_spelling_hint_from_the_lookup_note
- Root relative matches the symbol contract → tests/cases/root_relative.rs::root_relative_matches_the_symbol_contract
- Symbol answer of matches the symbol contract → tests/cases/symbol_answer_of.rs::symbol_answer_of_matches_the_symbol_contract
- Symbol id parse → tests/cases/symbol_id_parse.rs::symbol_id_parse
- Symbols in answer to JSON → tests/cases/symbols_in_answer_to_json.rs::symbols_in_answer_to_json
- No definition or id needs no catch up → tests/project_handle.rs::no_definition_or_id_needs_no_catch_up
- An existing supported file follows discovery → tests/project_handle.rs::scope_uses_project_sources_for_existing_and_missing_files
- A missing supported file follows its name and scope → tests/project_handle.rs::scope_uses_project_sources_for_existing_and_missing_files
- Configuration excludes existing and missing paths → tests/project_handle.rs::scope_uses_project_sources_for_existing_and_missing_files
- Unsupported extensions are rejected on either path → tests/project_handle.rs::scope_uses_project_sources_for_existing_and_missing_files
