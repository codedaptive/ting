# fts-tokens

- node_search_tokens keeps duplicate tokens in column order without joining adjacent columns → tests/search.rs::search_columns_are_separate
- node_search_tokens skips missing optional text and ignores file paths → tests/search.rs::search_columns_are_separate
- node_search_tokens includes documentation before signature tokens → tests/search.rs::search_columns_are_separate
- fts_tokens returns no tokens for empty or punctuation-only input → tests/unicode61.rs::identifiers_split_at_punctuation_but_keep_camel_case_and_digits_together
- fts_tokens keeps digits and camel case together and splits punctuation → tests/unicode61.rs::identifiers_split_at_punctuation_but_keep_camel_case_and_digits_together
- fts_tokens accepts letters, numbers, private use and unassigned characters → tests/unicode61.rs::letters_numbers_private_use_and_unassigned_characters_join_tokens
- fts_tokens splits at replacement characters and U+FFFE or U+FFFF → tests/unicode61.rs::letters_numbers_private_use_and_unassigned_characters_join_tokens
- fts_tokens folds case and single accents but preserves multiple marks → tests/unicode61.rs::folding_removes_single_accents_but_keeps_letters_with_multiple_marks
- fts_tokens ignores leading accents and keeps trailing ones in byte spans → tests/unicode61.rs::combining_accents_extend_only_an_existing_tokens_original_byte_span
- fts_tokens preserves words longer than 32768 bytes → tests/unicode61.rs::tokenization_defers_the_index_length_limit
