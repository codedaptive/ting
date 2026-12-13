//! The server lane's tests that run the built binary or read the real process table (rule 11: validation; the three procargs2 tests of `stop_servers_tests` run neither). `top_level_usage` and `version_binary`
//! run it with no command and with each version spelling; `index_commands` runs the index and maintenance commands;
//! `worktree_hook` runs the binary's `worktree-hook` command; `server_process` runs `serve --mcp` as hosts do, with
//! the machine server; `botlink` runs the binary's `botlink` operations against a machine server; `nav` runs the
//! binary's `node`, `files`, `callers`, `callees`, `impact` and `query` commands, and `status_json` its `status -j`.
//! `stop_servers` cleans up discoverable detached servers.

mod botlink;
mod index_commands;
mod nav;
mod server_process;
mod status_json;
#[cfg(unix)]
mod stop_servers;
#[cfg(unix)]
mod stop_servers_tests;
mod top_level_usage;
mod version_binary;
mod worktree_hook;

#[test]
fn binary_entry_points() {
    check_cases![
        top_level_usage::validation_executable_hints_use_program_name_in_top_level_usage,
        version_binary::validation_every_version_spelling_prints_the_package_version_and_commit,
        version_binary::validation_version_flags_ignore_trailing_arguments,
        version_binary::validation_index_trailing_v_is_verbose_not_the_version,
        worktree_hook::validation_sets_project_path_to_the_cwds_root_whatever_git_variables_it_inherits,
        worktree_hook::validation_every_failure_is_empty_output_and_exit_zero,
        botlink::validation_ping_list_call_and_rpc_reach_the_machine_server,
        #[cfg(unix)] botlink::validation_a_non_local_address_is_refused_with_64_and_nothing_starts,
        #[cfg(unix)] botlink::validation_a_link_named_program_botlink_starts_the_machine_server_when_none_runs,
    ];
}
