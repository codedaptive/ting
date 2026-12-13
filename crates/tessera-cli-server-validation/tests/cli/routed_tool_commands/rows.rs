use super::*;

#[test]
fn routed_tools_and_server_startup() {
    crate::cases::run(&[
        ("zit_explore_starts_server", || starts_and_answers(&["explore", "alpha"], &["alpha", "inside/a.rs", "pub fn alpha() {}"])),
        ("zit_node_starts_server", || starts_and_answers(&["node", "alpha"], &["alpha", "inside/a.rs", "pub fn alpha() {}"])),
        ("zit_suspects_starts_server", || starts_and_answers(&["suspects"], &["No suspect call edges."])),
        ("zit_cli_call_never_gets_the_guidance_note_explore", || guidance_note_case("explore")),
        ("zit_cli_call_never_gets_the_guidance_note_node", || guidance_note_case("node")),
        ("zit_cli_call_never_gets_the_guidance_note_suspects", || guidance_note_case("suspects")),
        #[cfg(unix)] ("zit_unopenable_index_fails_on_stderr_with_the_commands_words_explore", || unopenable_index_case("explore")),
        #[cfg(unix)] ("zit_unopenable_index_fails_on_stderr_with_the_commands_words_node", || unopenable_index_case("node")),
        #[cfg(unix)] ("zit_unopenable_index_fails_on_stderr_with_the_commands_words_suspects", || unopenable_index_case("suspects")),
        ("zit_explore_empty_error", || explore_case("empty")),
        ("zit_explore_project_from_outside", || explore_case("outside")),
        ("zit_explore_max_files", || explore_case("cap")),
        ("zit_node_file_symbols_only", || node_file_symbols_only_case("small")),
        ("zit_node_file_symbols_only_over_limit", || node_file_symbols_only_case("over_limit")),
        ("zit_suspects_default_report", || suspects_case("default")),
        ("zit_suspects_limit_and_zero_edges", || suspects_case("limited")),
        ("zit_suspects_all", || suspects_case("all")),
        ("zit_suspects_json_limit", || suspects_case("json")),
        ("zit_suspects_json_limit_zero_edges", || suspects_case("json_zero")),
        ("zit_suspects_empty_json", || suspects_case("empty_json")),
        ("zit_suspects_from_subdirectory", || suspects_case("subdir")),
        ("zit_suspects_relative_project", || suspects_case("relative")),
        ("zit_no_daemon_is_ignored_for_explore", zit_no_daemon_is_ignored_for_explore),
        ("zit_relative_state_dir_is_rejected", zit_relative_state_dir_is_rejected),
        ("zit_uncreatable_state_dir_reports_failure", zit_uncreatable_state_dir_reports_failure),
    ]);
}
