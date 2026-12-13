# Source ignore

- build_default_ignore protects dependencies and skips generated output → tests/rules.rs::project_negations_override_build_output_rules_but_keep_nested_dependencies_ignored
- build_default_ignore allows project negations for files and folders → tests/rules.rs::project_negations_override_build_output_rules_but_keep_nested_dependencies_ignored
- read_gitignore_patterns returns no lines for missing and empty files → tests/rules.rs::unreadable_and_binary_rules_are_absent
- read_gitignore_patterns rejects NUL and invalid UTF-8 → tests/rules.rs::unreadable_and_binary_rules_are_absent
- read_gitignore_patterns accepts LF and CRLF → tests/rules.rs::unreadable_and_binary_rules_are_absent
- build_default_ignore_with combines project and built-in rules → tests/rules.rs::unreadable_and_binary_rules_are_absent
