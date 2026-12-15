# cli-nav-cycles

- Cycles rejects invalid options and operand counts before lookup → tests/cases/cycles_command_tests.rs::cycles_rejects_invalid_options_and_operand_counts_before_lookup
- answer_cycles on an empty graph reports “No circular imports found” → tests/project_handle.rs::empty_project_reports_no_cycles
- A circular import lists its files and exits one: tests/imports.rs::rit_a_circular_import_lists_its_files_and_exits_one
- JSON prints the whole report and still exits one: tests/imports.rs::rit_json_prints_the_whole_report_and_still_exits_one
- A project without cycles says so and exits zero: tests/imports.rs::rit_a_project_without_cycles_says_so_and_exits_zero
- A long group shows its first files and JSON all of them: tests/imports.rs::rit_a_long_group_shows_its_first_files_and_json_all_of_them
