# cli-host-prompts

- Both kill switches end with 0 without reading input: tests/cases/forward_prompt_hook_tests.rs::zut_both_kill_switches_end_with_0_without_reading_input
- forward_prompt_hook forwards home, folder, launch directory and stdin via the quiet connection: tests/cases/forward_prompt_hook_tests.rs::quiet_request_keeps_payload_home_and_folder_and_drops_diagnostics
- forward_prompt_hook ignores a nonzero server exit and emits only stdout: tests/cases/forward_prompt_hook_tests.rs::quiet_request_keeps_payload_home_and_folder_and_drops_diagnostics
- Hook plan explores the indexed payload cwd and nothing from an unindexed one: tests/cases/hook_plan_tests.rs::rit_hook_plan_explores_the_indexed_payload_cwd_and_nothing_from_an_unindexed_one
- Prompt conversion follows javascript for falsy fields arrays and objects: tests/cases/hook_plan_tests.rs::prompt_conversion_follows_javascript_for_falsy_fields_arrays_and_objects
- Take returns the kept plan once for the same key: tests/cases/plan_memo_tests.rs::zut_take_returns_the_kept_plan_once_for_the_same_key
