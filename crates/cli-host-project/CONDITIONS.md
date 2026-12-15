# cli-host-project

- Help goes to stdout before state dir validation: tests/cases/project_command_tests.rs::zit_help_goes_to_stdout_before_state_dir_validation
- Parse error goes to stderr before state dir validation: tests/cases/project_command_tests.rs::zit_parse_error_goes_to_stderr_before_state_dir_validation
- Bare project prints help to stderr: tests/cases/project_command_tests.rs::zit_bare_project_prints_help_to_stderr
- Relative state dir is rejected before registry access: tests/cases/project_command_tests.rs::zit_relative_state_dir_is_rejected_before_registry_access
- Pin registers a root as pinned and list shows it as JSON and text: tests/cases/project_command_tests.rs::rit_pin_registers_a_root_as_pinned_and_list_shows_it_as_json_and_text
- Unpin clears the pinned bit and keeps the root registered: tests/cases/project_command_tests.rs::rit_unpin_clears_the_pinned_bit_and_keeps_the_root_registered
- Remove unregisters the root and deletes nothing: tests/cases/project_command_tests.rs::rit_remove_unregisters_the_root_and_deletes_nothing
