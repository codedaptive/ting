# Conditions

- is_ascii_identifier accepts a leading letter or underscore followed by word bytes: tests/identifiers.rs::identifiers_use_ascii_word_bytes
- is_ascii_identifier rejects empty and numeric starts, punctuation and non-ASCII names: tests/identifiers.rs::identifiers_use_ascii_word_bytes
- is_word_byte admits only letters, digits and underscore over all 256 bytes: tests/identifiers.rs::identifiers_use_ascii_word_bytes
- is_js_word_char includes dollar and excludes non-ASCII letters: tests/cases/is_js_word_char.rs::the_word_class_is_ascii_only
- is_plain_identifier permits a dollar sign and rejects invalid starts: tests/cases/is_plain_identifier.rs::only_ascii_identifiers_with_a_valid_start_pass
- rust_byte_column maps UTF-16 units across ASCII, Cyrillic and supplementary characters: tests/cases/rust_byte_column.rs::ascii_cyrillic_and_surrogate_pairs_map_to_utf8_boundaries
- rust_byte_column stays in bounds at invalid columns: tests/cases/rust_byte_column.rs::invalid_columns_do_not_split_a_scalar_or_run_past_the_line
- rust_byte_column preserves ASCII end positions and prefixes: tests/cases/rust_byte_column.rs::ascii_line_ends_and_non_ascii_after_an_ascii_prefix
