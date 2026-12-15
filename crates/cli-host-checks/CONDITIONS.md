# cli-host-checks

- Invalid arguments fail before project lookup: tests/cases/blast_command_tests.rs::invalid_arguments_fail_before_project_lookup
- Unknown option is rejected before project lookup: tests/cases/orphans_command_tests.rs::zit_unknown_option_is_rejected_before_project_lookup
- Missing or empty base is refused before index lookup: tests/cases/orphans_command_tests.rs::zit_missing_or_empty_base_is_refused_before_index_lookup
- Limit then edges are validated before root lookup: tests/cases/suspects_command_tests.rs::limit_then_edges_are_validated_before_root_lookup
- Suspects rejects positionals and unknown options: tests/cases/suspects_command_tests.rs::suspects_rejects_positionals_and_unknown_options
