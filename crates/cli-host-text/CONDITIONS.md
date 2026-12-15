# cli-host-text

- Short and exact limit payloads are unchanged: tests/cases/cap_prompt_hook_injection_tests.rs::zut_short_and_exact_limit_payloads_are_unchanged
- Oversize payload has explore notice and fits inline: tests/cases/cap_prompt_hook_injection_tests.rs::zut_oversize_payload_has_explore_notice_and_fits_inline
- Cap counts UTF-16 units and never splits surrogate pairs: tests/cases/cap_prompt_hook_injection_tests.rs::zut_cap_counts_utf16_units_and_never_splits_surrogate_pairs
- Only a complete host envelope suppresses the prompt: tests/cases/envelopes.rs::only_a_complete_host_envelope_suppresses_the_prompt
- Extracts camel pascal snake call and member tokens: tests/cases/extract_code_tokens_tests.rs::zut_extracts_camel_pascal_snake_call_and_member_tokens
- Prose and document filenames are excluded by case insensitive suffix: tests/cases/extract_code_tokens_tests.rs::prose_and_document_filenames_are_excluded_by_case_insensitive_suffix
- Non ascii letters do not extend ascii identifier runs: tests/cases/extract_code_tokens_tests.rs::zut_non_ascii_letters_do_not_extend_ascii_identifier_runs
- Tokens are deduplicated in pass and insertion order: tests/cases/extract_code_tokens_tests.rs::zut_tokens_are_deduplicated_in_pass_and_insertion_order
- Structural phrases match across languages and derived forms: tests/cases/has_structural_keyword_tests.rs::structural_phrases_match_across_languages_and_derived_forms
- Ordinary prose and code words do not trigger the hook: tests/cases/has_structural_keyword_tests.rs::ordinary_prose_and_code_words_do_not_trigger_the_hook
- Combining marks do not block keyword boundaries: tests/cases/has_structural_keyword_tests.rs::zut_combining_marks_do_not_block_keyword_boundaries
- Removes leading reminders with various separators: tests/cases/strip_system_reminders_tests.rs::zut_removes_leading_reminders_with_various_separators
- Keeps user text and other envelopes around reminders: tests/cases/strip_system_reminders_tests.rs::zut_keeps_user_text_and_other_envelopes_around_reminders
- Mentions and incomplete reminder tags are preserved: tests/cases/strip_system_reminders_tests.rs::zut_mentions_and_incomplete_reminder_tags_are_preserved
- Long paste of unclosed tags is preserved: tests/cases/strip_system_reminders_tests.rs::zut_long_paste_of_unclosed_tags_is_preserved
- Trim and tag whitespace include javascript bom: tests/cases/strip_system_reminders_tests.rs::zut_trim_and_tag_whitespace_include_javascript_bom
