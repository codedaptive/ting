# cli-nav-listing

- An empty index says to index first → tests/cases/file_listing.rs::zit_an_empty_index_says_to_index_first
- The filter is a plain path prefix and an empty one is unset → tests/cases/file_listing.rs::zit_the_filter_is_a_plain_path_prefix_and_an_empty_one_is_unset
- The pattern is an unanchored glob → tests/cases/file_listing.rs::zit_the_pattern_is_an_unanchored_glob
- Nothing left after the filters is an info answer → tests/cases/file_listing.rs::zit_nothing_left_after_the_filters_is_an_info_answer
- Json is every matching record in the stores order whatever the format → tests/cases/file_listing.rs::zit_json_is_every_matching_record_in_the_stores_order_whatever_the_format
- Max depth is parse int and an empty or nan one limits nothing → tests/cases/file_listing.rs::zit_max_depth_is_parse_int_and_an_empty_or_nan_one_limits_nothing
- Grouped and flat end with one blank line then the index line → tests/cases/file_listing.rs::zit_grouped_and_flat_end_with_one_blank_line_then_the_index_line
- Files ends with incomplete index alone from an unfinished index then stale then index lines → tests/cases/file_listing.rs::zit_files_ends_with_incomplete_index_alone_from_an_unfinished_index_then_stale_then_index_lines
- Callers callees and impact need their symbol before anything else → tests/cases/nav_command_tests.rs::callers_callees_and_impact_need_their_symbol_before_anything_else
- Callers callees and impact take their own options only → tests/cases/nav_command_tests.rs::callers_callees_and_impact_take_their_own_options_only
- Node without a symbol or a file asks for one before looking for an index → tests/cases/nav_command_tests.rs::node_without_a_symbol_or_a_file_asks_for_one_before_looking_for_an_index
- Help is the commands help on stdout with status zero and no index needed → tests/cases/nav_command_tests.rs::help_is_the_commands_help_on_stdout_with_status_zero_and_no_index_needed
- Query rejects invalid arguments before contacting the server → tests/cases/nav_command_tests.rs::query_rejects_invalid_arguments_before_contacting_the_server
- File paths and bare symbols choose distinct lookup modes → tests/cases/node_args_tests.rs::file_paths_and_bare_symbols_choose_distinct_lookup_modes
- Empty values are unset → tests/cases/node_args_tests.rs::empty_values_are_unset
- Limit and symbols only are handler arguments but offset is separate → tests/cases/node_args_tests.rs::limit_and_symbols_only_are_handler_arguments_but_offset_is_separate
- files_command on an empty graph reports “No files indexed” → tests/project_handle.rs::empty_project_reports_no_files
