//! The MCP server driven over a pipe with a fake tool: `serve_lines` runs on its own thread, reading requests
//! from one OS pipe and writing answers to another, as a client's stdio would. `machine_server` drives the
//! machine server over its Unix socket. `serve_real_tools` serves the tools lane's tools over a real index.
//! `checkpoint_cli` runs the built binary's `checkpoint` command over a real index through a machine server of its
//! own. `orphans_cli` runs the built binary's `orphans` command the same way. `botlink_starts_server` checks that botlink starts a machine server for socket and HTTP pings;
//! `botlink_no_stderr` that botlink never writes stderr, whether it fails or succeeds.
//! `serve_mcp_ping_without_server` that `serve --mcp` answers `ping` while no server has said hello.
//! `local_ipc_round_trip` drives the server's local connection (Unix socket, Windows named pipe).
//! `xiu_part_b` and `xiu_part_c` compare Xiu CLI and MCP answers over the real index built by `xiu_fixture`,
//! and check each text answer's `Index:` tail and, where owed, its completeness line against the JSON.
//! `cli_command_first_open_sync` checks catch-up of an old index opened by a CLI control request.
//! `prompt_hook_first_open` compares prompt-hook answers before and after the server holds a project.
//! `cli_index_dir` checks CLI index-folder selection and the machine server's MCP folder.
//! `cut_short_callers` checks MCP callers answers from an incomplete index while a build is reported.
//! `stop_signal_at_publish` checks shutdown when SIGTERM arrives as the server lock appears.

#[path = "../fixtures/process/mod.rs"]
mod process;
#[path = "../fixtures/process/input.rs"]
mod input;
#[path = "../fixtures/process/builder.rs"]
mod running_builder;
#[macro_use]
#[path = "../fixtures/cases.rs"]
mod cases;

mod client;
use client::*;
mod pipe;
use pipe::*;

// These CLI fixtures are shared with this binary; some of their other helpers are unused here.
#[allow(dead_code)]
#[path = "../cli/catch_up_ends.rs"] mod catch_up_ends;
#[allow(dead_code)]
#[path = "../cli/cli_server.rs"] mod cli_server;
#[allow(dead_code)]
#[path = "../cli/hold_slot.rs"] mod hold_slot;
#[allow(dead_code)]
#[path = "../cli/index_state_masked.rs"] mod index_state_masked;
#[allow(dead_code)]
#[path = "../cli/process_slot.rs"] mod process_slot;
#[allow(dead_code)]
#[path = "../cli/wait_for_catch_up.rs"] mod wait_for_catch_up;
mod xiu_fixture;
mod xiu_part_b;
mod xiu_part_c;

mod botlink_no_stderr;
mod botlink_starts_server;
mod builder_fresh_sync_paths;
mod checkpoint_cli;
mod cli_command_first_open_sync;
mod cli_index_dir;
mod cut_short_callers;
mod daemon_start_hello;
mod fake_tool;
mod fixture;
mod http_server;
mod local_ipc_round_trip;
mod machine_server;
mod orphans_cli;
mod overlay_opener;
mod prompt_hook_first_open;
mod serve_mcp_ping_without_server;
mod serve_real_tools;
mod server_core_nearest_index_root;
mod stop_signal_at_publish;

use fake_tool::EchoTool;
use fixture::{git, init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use ::project_roots::resolve_repo_anchor;
use ::project_roots::MISSING_PROJECT_PATH_TEXT;
use ::server_host_session::protocol::serve_lines;
use ::server_host_session::protocol::Session;
use ::server_core_tools::protocol::ToolRegistry;

#[test]
fn botlink_start_and_diagnostics() {
    check_cases![
        #[cfg(unix)] botlink_no_stderr::zit_botlink_no_stderr_when_an_older_server_cannot_be_proven,
        #[cfg(unix)] botlink_no_stderr::zit_botlink_no_stderr_when_the_given_socket_runs_another_version,
        botlink_no_stderr::zit_botlink_no_stderr_with_no_daemon_set,
        botlink_no_stderr::zit_botlink_no_stderr_when_the_state_dir_cannot_be_made,
        botlink_no_stderr::zit_botlink_no_stderr_for_a_relative_state_dir,
        botlink_no_stderr::zit_botlink_no_stderr_and_no_start_for_a_given_address,
        botlink_starts_server::zit_botlink_starts_server_for_ping,
    ];
}

#[test]
fn mcp_session_answers() {
    check_cases![
        the_server_answers_a_client_over_a_pipe,
        #[cfg(unix)] machine_server::maintenance_record_is_absent_from_machine_server_answers,
        serve_real_tools::rit_a_session_through_the_server_answers_status_and_files_from_the_index,
        serve_real_tools::rit_maintenance_record_is_absent_from_real_tool_answers,
        cut_short_callers::zit_mcp_callers_on_a_cut_short_index_answers_its_state_not_the_building_note,
        orphans_cli::rit_base_text_report_lists_lonely_new,
        orphans_cli::rit_base_json_report_parses_and_names_lonely_new,
        orphans_cli::rit_unknown_base_is_stderr_and_failure,
    ];
}

#[test]
fn local_connections_and_cleanup() {
    check_cases![
        daemon_start_hello::takes_the_lock_listens_and_greets_every_connection_with_its_hello,
        local_ipc_round_trip::local_ipc_round_trip,
        #[cfg(unix)] machine_server::an_idle_project_closes_and_a_released_one_closes_at_once,
        #[cfg(unix)] machine_server::stop_closes_every_client_and_removes_the_lock_and_socket,
    ];
}

#[test]
fn index_selection_overlays_and_first_open() {
    check_cases![
        server_core_nearest_index_root::rit_a_named_folder_admits_only_its_own_index_and_none_the_default,
        server_core_nearest_index_root::rit_walks_up_to_the_nearest_schema_bearing_index_including_the_start,
        server_core_nearest_index_root::rit_directories_empty_or_foreign_databases_do_not_capture_the_walk,
        #[cfg(unix)] server_core_nearest_index_root::rit_a_data_folder_without_a_database_is_no_index_and_recovery_lexical_alias_keeps_its_spelling,
        #[cfg(unix)] server_core_nearest_index_root::rit_recovery_lexical_parent_index_wins_over_the_index_above_a_symlink_target,
        overlay_opener::zit_registered_overlay_answers_callers_with_merged_rows,
        overlay_opener::zit_moved_base_whose_catch_up_cannot_finish_answers_guidance,
        overlay_opener::zit_moved_base_is_caught_up_before_the_answer,
        #[cfg(unix)] builder_fresh_sync_paths::zit_fresh_sync_paths_passes_through_the_builder_result,
        #[cfg(unix)] cli_command_first_open_sync::zit_cli_command_first_open_queues_one_catch_up,
        #[cfg(unix)] prompt_hook_first_open::zit_a_prompt_hook_on_a_project_the_server_has_not_opened_answers_as_once_it_is_held,
    ];
}
