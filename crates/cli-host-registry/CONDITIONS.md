# cli-host-registry

- Empty registry lists the info line or an empty projects array: tests/cases/run_project_list_tests.rs::rit_empty_registry_lists_the_info_line_or_an_empty_projects_array
- Registered roots list as text and JSON sorted by root: tests/cases/run_project_list_tests.rs::rit_registered_roots_list_as_text_and_json_sorted_by_root
- Missing directory is an error and registers nothing: tests/cases/run_project_pin_tests.rs::rit_missing_directory_is_an_error_and_registers_nothing
- A directory inside an index pins the index root: tests/cases/run_project_pin_tests.rs::rit_a_directory_inside_an_index_pins_the_index_root
- An unindexed directory outside git pins itself with no common dir: tests/cases/run_project_pin_tests.rs::rit_an_unindexed_directory_outside_git_pins_itself_with_no_common_dir
- A recorded common dir is kept: tests/cases/run_project_pin_tests.rs::rit_a_recorded_common_dir_is_kept
- A wrong case spelling pins the real case root: tests/cases/run_project_pin_tests.rs::rit_a_wrong_case_spelling_pins_the_real_case_root
- An unregistered path is an info line: tests/cases/run_project_remove_tests.rs::rit_an_unregistered_path_is_an_info_line
- A path inside an index unregisters the root and names the path as given: tests/cases/run_project_remove_tests.rs::rit_a_path_inside_an_index_unregisters_the_root_and_names_the_path_as_given
- Falls back to the path as given when the index root has no record: tests/cases/run_project_remove_tests.rs::rit_falls_back_to_the_path_as_given_when_the_index_root_has_no_record
- A missing directory is an error and starts no builder: tests/cases/run_project_seed_tests.rs::a_missing_directory_is_an_error_and_starts_no_builder
- A path inside an index unpins the index root and keeps it registered: tests/cases/run_project_unpin_tests.rs::rit_a_path_inside_an_index_unpins_the_index_root_and_keeps_it_registered
- Falls back to the path as given when the index root has no record: tests/cases/run_project_unpin_tests.rs::rit_falls_back_to_the_path_as_given_when_the_index_root_has_no_record
