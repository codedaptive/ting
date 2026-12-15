# cli-stats

- stats defaults to seven days: tests/report.rs::default_report_groups_answers_in_folder_order
- stats groups repeated folders and reports them in folder order: tests/report.rs::default_report_groups_answers_in_folder_order
- stats counts zero savings as an answer: tests/report.rs::default_report_groups_answers_in_folder_order
- stats emits the requested JSON keys and totals: tests/report.rs::default_report_groups_answers_in_folder_order
- stats accepts separated hours and attached days: tests/report.rs::empty_period_and_explicit_units
- stats accepts a zero duration: tests/report.rs::empty_period_and_explicit_units
- stats returns an empty repository list and zero totals for no answers: tests/report.rs::empty_period_and_explicit_units
- stats labels estimates and explains the calculation: tests/report.rs::text_explains_estimates_and_preserves_large_totals
- stats prints each repository and the total: tests/report.rs::text_explains_estimates_and_preserves_large_totals
- stats sums beyond the largest single recorded count: tests/report.rs::text_explains_estimates_and_preserves_large_totals
- stats displays help for either flag without reading: tests/report.rs::help_and_invalid_arguments_do_not_read
- stats rejects a missing value or unit: tests/report.rs::help_and_invalid_arguments_do_not_read
- stats rejects negative, fractional and unsupported durations: tests/report.rs::help_and_invalid_arguments_do_not_read
- stats rejects duration overflow: tests/report.rs::help_and_invalid_arguments_do_not_read
- stats rejects unknown flags and positional arguments: tests/report.rs::help_and_invalid_arguments_do_not_read
- stats returns the reader error without a partial report: tests/report.rs::read_errors_discard_partial_results
