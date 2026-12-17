# cli-support-help

- Help wraps at word boundaries without splitting hyphenated terms: tests/cases/commander_help_item_tests.rs::help_wraps_at_word_boundaries_without_splitting_hyphenated_terms
- Milliseconds seconds then minutes as the fork: tests/cases/format_duration_tests.rs::milliseconds_seconds_then_minutes_as_the_fork
- program_help opens with usage and lists options before commands: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- program_help expands program placeholders and ends with one newline: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- program_help hides internal commands: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- command_help_row recognizes both daemon spellings: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- command_help_row rejects empty, unknown and internal names: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- wrap_words returns one empty line for empty input: tests/usage.rs::wrapping_counts_characters_and_never_splits_a_word
- wrap_words counts Unicode characters at the width boundary: tests/usage.rs::wrapping_counts_characters_and_never_splits_a_word
- wrap_words moves a word that exceeds the remaining width to the next line: tests/usage.rs::wrapping_counts_characters_and_never_splits_a_word
- wrap_words keeps whole words at zero width: tests/usage.rs::wrapping_counts_characters_and_never_splits_a_word
- program_help lists refactor-candidates with its command description → tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
- program_help and command_help_row list stats: tests/usage.rs::program_help_expands_aliases_and_hides_internal_commands
