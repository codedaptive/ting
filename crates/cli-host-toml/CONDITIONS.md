# cli-host-toml

- Add escapes basic string and separates tables: tests/cases/add_toml_mcp_entry_tests.rs::zut_add_escapes_basic_string_and_separates_tables
- Detects only trimmed ccting table header: tests/cases/has_toml_ccting_entry_tests.rs::zut_detects_only_trimmed_ccting_table_header
- Quoted dotted and inline entries are already owned: tests/cases/has_toml_ccting_entry_tests.rs::quoted_dotted_and_inline_entries_are_already_owned
- Unrelated toml is not an entry: tests/cases/has_toml_ccting_entry_tests.rs::zut_unrelated_toml_is_not_an_entry
- Malformed quoted keys do not name an entry: tests/cases/has_toml_ccting_entry_tests.rs::malformed_quoted_keys_do_not_name_an_entry
- Remove round trips the http block and refuses a foreign url: tests/cases/remove_toml_mcp_entry_tests.rs::zut_remove_round_trips_the_http_block_and_refuses_a_foreign_url
- Remove round trips input and preserves following table: tests/cases/remove_toml_mcp_entry_tests.rs::zut_remove_round_trips_input_and_preserves_following_table
- Foreign entries subtables and embedded commands are preserved: tests/cases/remove_toml_mcp_entry_tests.rs::foreign_entries_subtables_and_embedded_commands_are_preserved
- Comments and quotes do not change the owned header: tests/cases/remove_toml_mcp_entry_tests.rs::comments_and_quotes_do_not_change_the_owned_header
- Multiline values are removed with their table: tests/cases/remove_toml_mcp_entry_tests.rs::multiline_values_are_removed_with_their_table
