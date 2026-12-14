# tool-support-xiu

- Byte range matches the symbol contract → tests/cases/byte_range.rs::byte_range_matches_the_symbol_contract
- Ambiguity preserves order and staleness but never returns source → tests/cases/disambiguation.rs::ambiguity_preserves_order_and_staleness_but_never_returns_source
- A miss keeps only the spelling hint from the lookup note → tests/cases/disambiguation.rs::a_miss_keeps_only_the_spelling_hint_from_the_lookup_note
- Root relative matches the symbol contract → tests/cases/root_relative.rs::root_relative_matches_the_symbol_contract
- Symbol answer of matches the symbol contract → tests/cases/symbol_answer_of.rs::symbol_answer_of_matches_the_symbol_contract
- Symbol id parse → tests/cases/symbol_id_parse.rs::symbol_id_parse
- Symbols in answer to JSON → tests/cases/symbols_in_answer_to_json.rs::symbols_in_answer_to_json
- No definition or id needs no catch up → tests/project_handle.rs::no_definition_or_id_needs_no_catch_up
- SourceFile::read resolves a link to its canonical key and preserves invalid UTF-8 → tests/sources.rs::raw_source
- SourceFile::read preserves every byte beyond the indexing limit → tests/sources.rs::raw_source
- SourceFile::read rejects missing paths, directories and dangling links → tests/sources.rs::refusals
- SourceFile::read and files_json refuse lexical and symbolic escapes → tests/sources.rs::refusals
- indexes_path accepts current and absent source names → tests/sources.rs::source_scope
- indexes_path excludes ignored files, ignored missing names and unsupported paths → tests/sources.rs::source_scope
- id_file recognizes only exact existing keys for unrecorded files → tests/sources.rs::source_scope
