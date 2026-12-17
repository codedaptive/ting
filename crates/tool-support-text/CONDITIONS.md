# Tool text

- follow_up_name qualifies methods with a valid owner: tests/cases/followups.rs::only_method_identifiers_gain_an_owner
- follow_up_name leaves functions, missing qualifications, paths and invalid identifiers alone: tests/cases/followups.rs::only_method_identifiers_gain_an_owner
- number_source_lines uses the requested starting number and tab separators: tests/cases/number_source_lines.rs::preserves_whitespace_unicode_and_the_final_empty_line
- number_source_lines preserves CR, Unicode, empty input and a final empty line: tests/cases/number_source_lines.rs::preserves_whitespace_unicode_and_the_final_empty_line
- megabytes_fixed_two prints zero and integral MiB with two places: tests/cases/truncate_output.rs::rounds_to_two_places_with_ties_up_as_to_fixed
- megabytes_fixed_two rounds half up and carries into the integer part: tests/cases/truncate_output.rs::rounds_to_two_places_with_ties_up_as_to_fixed
- truncate_output leaves text at the limit unchanged: tests/cases/truncate_output.rs::text_within_the_limit_is_unchanged
- truncate_output counts UTF-16 units and keeps the last pair intact: tests/cases/truncate_output.rs::the_limit_counts_utf16_units_and_keeps_a_pair_whole
- truncate_output uses a newline strictly beyond eighty percent: tests/cases/truncate_output.rs::the_cap_and_the_eighty_percent_threshold_are_the_forks
- truncate_output cuts at the cap when the newline is exactly at eighty percent: tests/cases/truncate_output.rs::the_cap_and_the_eighty_percent_threshold_are_the_forks
