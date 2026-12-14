# cli-nav-support

- Help switches override unknown flags and invalid operand counts → tests/cases/help_flags.rs::help_switches_override_unknown_flags_and_invalid_operand_counts
- Value parsing and option boundaries take precedence over help → tests/cases/help_flags.rs::value_parsing_and_option_boundaries_take_precedence_over_help
- js_parse_int stops at the first character after the decimal digits → tests/cases/js_parse_int_tests.rs::decimal_digits_up_to_the_first_non_digit
- js_parse_int skips only leading JavaScript whitespace → tests/cases/js_parse_int_tests.rs::rit_leading_javascript_whitespace_is_skipped_and_nothing_else
- js_parse_int returns NaN when no digit is present → tests/cases/js_parse_int_tests.rs::no_digit_is_nan
- Huge digit strings round as f64 and overflow to infinity → tests/cases/js_parse_int_tests.rs::huge_digit_strings_round_as_f64_and_overflow_to_infinity
- Slice bounds truncate count back and clamp to the list → tests/cases/js_slice_end_tests.rs::slice_bounds_truncate_count_back_and_clamp_to_the_list
- The start is the path against the working directory or the working directory → tests/cases/nav_start_tests.rs::zut_the_start_is_the_path_against_the_working_directory_or_the_working_directory
- Node gives its guidance and every other command the plain line → tests/cases/not_initialized_text_tests.rs::zut_node_gives_its_guidance_and_every_other_command_the_plain_line
- Separate and long forms set the long key → tests/cases/parse_nav_args_tests.rs::separate_and_long_forms_set_the_long_key
- A value consumes the rest of a short flag or the next token → tests/cases/parse_nav_args_tests.rs::a_value_consumes_the_rest_of_a_short_flag_or_the_next_token
- Combined flags are scanned until a value or an error → tests/cases/parse_nav_args_tests.rs::combined_flags_are_scanned_until_a_value_or_an_error
- A negative number is an operand when no option is spelled like one → tests/cases/parse_nav_args_tests.rs::a_negative_number_is_an_operand_when_no_option_is_spelled_like_one
- Missing values precede unknown flags then operand errors → tests/cases/parse_nav_args_tests.rs::missing_values_precede_unknown_flags_then_operand_errors
- A lone dash is an operand and a double dash ends the options → tests/cases/parse_nav_args_tests.rs::a_lone_dash_is_an_operand_and_a_double_dash_ends_the_options
- Only exact color tokens are removed even after the end marker → tests/cases/strip_color_flags_tests.rs::only_exact_color_tokens_are_removed_even_after_the_end_marker
- The rebuild warning reads the lock in the folder asked about → tests/cases/warn_rebuild_in_progress_tests.rs::zit_the_rebuild_warning_reads_the_lock_in_the_folder_asked_about
- Plain index error writes no guidance → tests/project_handle.rs::plain_index_error_writes_no_guidance
