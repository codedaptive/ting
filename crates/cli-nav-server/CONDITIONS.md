# cli-nav-server

- A circular import lists its files and exits one → tests/cases/cycles_command_tests.rs::rit_a_circular_import_lists_its_files_and_exits_one
- Json prints the whole report and still exits one → tests/cases/cycles_command_tests.rs::rit_json_prints_the_whole_report_and_still_exits_one
- A project without cycles says so and exits zero → tests/cases/cycles_command_tests.rs::rit_a_project_without_cycles_says_so_and_exits_zero
- A long group shows its first files and JSON all of them → tests/cases/cycles_command_tests.rs::rit_a_long_group_shows_its_first_files_and_json_all_of_them
- An unreadable index is a cycles failure not an empty report → tests/cases/cycles_command_tests.rs::rit_an_unreadable_index_is_a_cycles_failure_not_an_empty_report
- Lists a traits implementors and marks the cfg test mock as test code → tests/cases/implementors.rs::rit_lists_a_traits_implementors_and_marks_the_cfg_test_mock_as_test_code
- Prints one line per implementor with its location and a test tag → tests/cases/implementors.rs::rit_prints_one_line_per_implementor_with_its_location_and_a_test_tag
- Lists direct implementors by default and follows subclasses with depth → tests/cases/implementors.rs::rit_lists_direct_implementors_by_default_and_follows_subclasses_with_depth
- The server answers from the index root and says what stopped it → tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- Qwmqmrxu node does not leave a graph error for callers → tests/cases/nav_cli_command_tests.rs::zit_qwmqmrxu_node_does_not_leave_a_graph_error_for_callers
- The server opens the index in the requests folder → tests/cases/nav_cli_command_tests.rs::zit_the_server_opens_the_index_in_the_requests_folder
- Node symbols JSON indexed file → tests/cases/node_symbols_command_tests.rs::zit_node_symbols_json_indexed_file
- Node symbols JSON missing file → tests/cases/node_symbols_command_tests.rs::zit_node_symbols_json_missing_file
- files passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
