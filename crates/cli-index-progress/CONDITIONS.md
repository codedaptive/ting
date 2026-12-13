# Index progress and summaries

## parse_index_args and IndexOptions

- No operand leaves the path unset → tests/cases/parse_index_args_tests.rs::empty_dashed_and_escaped_paths_are_positional
- Empty text and a lone dash are literal paths → tests/cases/parse_index_args_tests.rs::empty_dashed_and_escaped_paths_are_positional
- After the first double dash even flag spellings are positional → tests/cases/parse_index_args_tests.rs::empty_dashed_and_escaped_paths_are_positional
- init accepts grouped force, verbose and yes with a path → tests/cases/parse_index_args_tests.rs::each_command_accepts_its_flags_including_short_groups
- init accepts the index switch without changing options → tests/cases/parse_index_args_tests.rs::each_command_accepts_its_flags_including_short_groups
- index accepts force, quiet and verbose before or after its path → tests/cases/parse_index_args_tests.rs::each_command_accepts_its_flags_including_short_groups
- sync accepts quiet and uninit accepts force → tests/cases/parse_index_args_tests.rs::each_command_accepts_its_flags_including_short_groups
- Unsupported switches identify the offending option, including within groups → tests/cases/parse_index_args_tests.rs::refusals_identify_the_unknown_flag_or_excess_operand_count
- A second operand reports the command and count → tests/cases/parse_index_args_tests.rs::refusals_identify_the_unknown_flag_or_excess_operand_count

## format_number and log_line

- Zero and counts below a thousand have no separator → tests/contract.rs::decimal_groups
- Thousands and millions group digits from the right → tests/contract.rs::decimal_groups
- Plain success, info, warning and error lines use the selected glyph → tests/contract.rs::line_styles
- Plain message lines add no prefix → tests/contract.rs::line_styles
- Clack uses the level symbol and frames continuation lines → tests/contract.rs::line_styles
- Either style returns output errors even with empty text → tests/contract.rs::full_sink

## phase_line and verbose_progress

- phase_line emits each visible transition once and updates the last phase → tests/cases/phase_line_tests.rs::zut_phase_changes_ignore_batch_stores_and_repeated_reports
- Storing between parsing reports leaves the last phase unchanged → tests/cases/phase_line_tests.rs::zut_phase_changes_ignore_batch_stores_and_repeated_reports
- Initial storage emits nothing and leaves the phase unset → tests/cases/phase_line_tests.rs::zut_initial_storing_report_is_silent_and_does_not_change_last_phase
- A failed phase write returns the error after recording the transition → tests/contract.rs::full_sink
- verbose_progress rounds seconds to tenths and includes a nonempty filename → tests/cases/verbose_progress_tests.rs::phases_five_percent_steps_and_scanning_counts_match_the_fork
- With a known total, small percentage changes are suppressed → tests/cases/verbose_progress_tests.rs::phases_five_percent_steps_and_scanning_counts_match_the_fork
- Unknown totals report the first file and each thousand → tests/cases/verbose_progress_tests.rs::phases_five_percent_steps_and_scanning_counts_match_the_fork
- Zero and intermediate scan counts stay silent → tests/cases/verbose_progress_tests.rs::the_file_suffix_is_left_out_when_absent_or_empty_and_scanning_counts_only_round_numbers
- Empty and missing filenames have no suffix → tests/cases/verbose_progress_tests.rs::the_file_suffix_is_left_out_when_absent_or_empty_and_scanning_counts_only_round_numbers
- A new phase resets progress, including storage → tests/cases/verbose_progress_tests.rs::each_phase_is_named_and_a_new_phase_restarts_the_percentage_steps
- Completion always prints the final item → tests/cases/verbose_progress_tests.rs::the_last_item_is_printed_even_inside_a_percentage_step
- Output failures reach the caller → tests/cases/verbose_progress_tests.rs::a_failed_write_is_returned_to_the_caller

## print_index_result

- A failed build with no counts uses the diagnostic or a fallback → tests/cases/print_index_result_tests.rs::failed_lock_is_never_reported_as_an_empty_project
- Early failure skips warnings and selects the first error → tests/cases/recovery_groups.rs::recovery_renderer_early_failure_reports_the_first_error_and_only_then_falls_back
- Indexed files still get a summary after partial failure → tests/cases/recovery_groups.rs::recovery_renderer_early_failure_reports_the_first_error_and_only_then_falls_back
- Indexed files report grouped counts, elapsed time and parse failures → tests/cases/print_index_result_tests.rs::reports_counts_warnings_and_ordered_error_breakdown
- An empty project reports no files → tests/cases/print_index_result_tests.rs::empty_unsupported_and_all_error_projects_are_distinct
- Unsupported files alone produce an inactivity warning → tests/cases/print_index_result_tests.rs::empty_unsupported_and_all_error_projects_are_distinct
- All files failing produces a failure count → tests/cases/print_index_result_tests.rs::empty_unsupported_and_all_error_projects_are_distinct
- Parse, partial and salvage warnings appear in that order → tests/cases/recovery_groups.rs::recovery_renderer_warning_groups_keep_fixed_order_whatever_the_input_order
- Salvaged files are reported even without hard errors → tests/cases/print_index_result_tests.rs::salvaged_source_is_visible_even_without_hard_errors
- Only samples beyond three paths have an ellipsis → tests/cases/recovery_groups.rs::recovery_renderer_salvage_samples_three_files_then_ellipsis
- The breakdown counts only errors in first-seen order → tests/cases/recovery_groups.rs::recovery_renderer_error_breakdown_is_first_seen_and_counts_only_errors
- Missing and empty codes share the unknown label, custom codes survive → tests/cases/recovery_groups.rs::recovery_renderer_error_breakdown_is_first_seen_and_counts_only_errors
- Project errors or salvage produce one log hint, non-project output omits it → tests/cases/recovery_output.rs::recovery_renderer_footers_appear_only_under_their_conditions
- Only partial success reports the index as usable after errors → tests/cases/recovery_output.rs::recovery_renderer_footers_appear_only_under_their_conditions
- A failed write anywhere in the report returns its error → tests/cases/recovery_output.rs::recovery_renderer_every_write_failure_is_returned_to_the_caller
