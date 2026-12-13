# Source liquid

- parse_json stores child offsets and puts the root last → tests/parsing.rs::reads_nested_values_with_offsets_and_the_root_last
- parse_json retains duplicate keys in order → tests/parsing.rs::keeps_duplicate_keys_in_order
- parse_json accepts trailing commas only in JSONC → tests/parsing.rs::the_fork_s_trailing_comma_case_reads_with_jsonc_only
- parse_json rejects malformed strings, containers and numbers → tests/parsing.rs::every_other_error_npm_jsonc_parser_reports_fails
- parse_json preserves lone surrogates → tests/parsing.rs::a_lone_surrogate_escape_reads
- parse_json reads deeply nested containers without recursion → tests/parsing.rs::no_nesting_depth_overflows_it
