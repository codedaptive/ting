# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- Match cfml include refuses the including file: tests/match_cfml_include.rs::match_cfml_include_refuses_the_including_file
- Match cfml include selects the same directory file not an import: tests/match_cfml_include.rs::match_cfml_include_selects_the_same_directory_file_not_an_import
- Match cfml include claims a missing file despite a symbol decoy: tests/match_cfml_include.rs::match_cfml_include_claims_a_missing_file_despite_a_symbol_decoy
- Match cfml include applies the language gate: tests/match_cfml_include.rs::match_cfml_include_applies_the_language_gate
- Match cfml include claims slash and backslash paths without extensions: tests/match_cfml_include.rs::match_cfml_include_claims_slash_and_backslash_paths_without_extensions
