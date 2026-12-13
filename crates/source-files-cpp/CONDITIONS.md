# Source cpp

- RawStrings::mask accepts every prefix and keeps line endings → tests/literals.rs::masks_raw_literals_with_any_prefix_keeping_line_endings
- RawStrings::mask skips comments, literals and words → tests/literals.rs::skips_openers_in_comments_literals_and_words
- RawStrings::mask runs to the end on missing closers → tests/literals.rs::an_unterminated_literal_runs_to_the_end_and_a_long_delimiter_opens_none
- RawStrings::mask ignores overlong delimiters → tests/literals.rs::an_unterminated_literal_runs_to_the_end_and_a_long_delimiter_opens_none
- literal_end reads strings and prefixed character literals → tests/literals.rs::reads_strings_and_prefixed_character_literals
- literal_end rejects digit separators and dangling escapes → tests/literals.rs::a_digit_separator_or_a_trailing_backslash_is_no_literal
