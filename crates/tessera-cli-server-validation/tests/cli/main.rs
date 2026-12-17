//! `serve --mcp` end to end through the CLI's `serve_command` and an in-process machine server, with a fake tool (`echo`) in a git repository
//! fixture (`repo`): launch settings (the anchor from `-p` or the working directory, `--focus`) reach the session
//! and the tool. `process_slot` coordinates the tests that start processes; `affected_route` runs `affected --help`
//! through `cli::run` and proves through the built binary that `affected` reads piped stdin only under `--stdin`; `partial_answer_sign` checks CLI answers in sparse folders (each command through the built
//! binary and a machine server); `routed_tool_commands` runs `explore`, `node` text and `suspects` through the
//! built binary, and `tool_form_commands` runs `blast` and `orphans`; `nav_through_server` runs the navigation
//! commands through the built binary and a machine server; `cli_same_answer` compares `callers` and `impact` answers with MCP and checks `affected`'s;
//! `server_answered_commands` runs `context`, `affected`
//! and `grep` the same way, and `server_index_walk` runs commands from below a 0-byte index file; `project_seed` runs `project seed` through `project_command`, and `project_register` runs
//! `project register` through the built binary and a machine server; `project_register_command` runs `project
//! register` through `project_command` and an in-process machine server over git working copies; `project_register_base_check` runs `project register` through the
//! built binary and a machine server against bad and good bases. The other tests that run the built binary are in
//! tests/validation/server, and
//! tests/validation/main.rs includes `process_slot`, `hold_slot`, `repo` and `echo` by path.
//! `cli_server` shares the machine-server fixture with server tests.
//! `symbol_folder_line` checks symbol folder revisions in text; `xiu_commands` checks the Xiu tool-form commands
//! against their server answers; `masked_status_text` and
//! `masked_status_json` mask the status fields that vary (paths, sizes, times, versions) and, in text, collapse the
//! kind rows for the CLI integration tests. `index_commands_through_server` checks unlock, index and symlinked init;
//! `ignored_repo_offer` checks the offer to include nested ignored repositories; `affected_held_build` checks an
//! unfinished index, and `first_build_note` checks commands during a first build.

#[path = "../fixtures/process/mod.rs"]
mod process;
#[path = "../fixtures/process/input.rs"]
mod input;
#[path = "../fixtures/process/builder.rs"]
mod running_builder;
#[macro_use]
#[path = "../fixtures/cases.rs"]
mod cases;

mod serve;
mod launch;
use launch::*;
use process::RunningDaemon;

mod affected_held_build;
mod affected_route;
mod catch_up_ends;
mod cli_same_answer;
mod cli_server;
mod cli_support_resolve_project_path;
mod dispatch;
mod echo;
mod first_build_note;
mod hold_slot;
mod ignored_repo_offer;
mod index_commands_through_server;
mod index_state_masked;
#[cfg(target_os = "macos")]
mod masked_status_json;
#[cfg(target_os = "macos")]
mod masked_status_text;
// Its proof that no command opens the index runs each command under macOS `sandbox-exec`.
#[cfg(target_os = "macos")]
mod no_cli_index_open;
mod nav_through_server;
mod partial_answer_sign;
mod process_slot;
mod process_slot_tests;
mod prompt_hook_quiet;
mod project_register;
mod project_register_base_check;
mod project_register_command;
mod project_seed;
mod repo;
mod routed_tool_commands;
mod server_answered_commands;
mod server_index_walk;
mod settle_index;
mod symbol_folder_line;
mod tool_form_commands;
mod wait_for_catch_up;
mod xiu_commands;

use crate::echo::Echo;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;
use ::cli_support_server::ServeMode;
use ::server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use ::server_host_daemon::daemon::Daemon;
use ::ccsrv_daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use std::path::Path;
use ::cli_support_terminal::glyphs_for_terminal;
use ::cli_host_server::serve_command;
use ::cli_support_server::ServeEnv;
use ::server_core_tools::protocol::ToolRegistry;

#[test]
fn index_discovery_and_maintenance() {
    check_cases![
        index_commands_through_server::zit_unlock_then_index_through_server,
        #[cfg(unix)] index_commands_through_server::zit_init_through_symlinked_folder_has_no_windows_notice,
        server_index_walk::zit_a_command_below_a_zero_byte_index_answers_from_the_initialized_index_above,
        ignored_repo_offer::zit_init_on_an_empty_super_repo_warns_and_prints_the_include_ignored_hint,
        ignored_repo_offer::zit_init_that_indexed_nodes_prints_no_offer,
        ignored_repo_offer::zit_index_that_indexed_nodes_prints_no_offer,
        ignored_repo_offer::zit_quiet_index_prints_nothing_for_the_offer,
        ignored_repo_offer::interactive_reindex,
    ];
}

#[test]
fn project_registration_and_seeding() {
    check_cases![
        project_register::zit_register_records_the_layer_refuses_another_base_and_does_not_pin,
        project_register_base_check::zit_project_register_refuses_a_bad_base_through_the_server,
        project_register_command::zit_project_register_command,
        project_seed::zit_seeds_a_worktree_from_its_indexed_sibling,
        project_seed::zit_a_worktree_with_no_indexed_sibling_exits_3,
        project_seed::zit_a_seed_that_fails_exits_1,
        project_seed::zit_seeds_through_a_running_server,
    ];
}

#[test]
fn routed_answers_and_index_state() {
    check_cases![
        nav_through_server::zit_navigation_commands_print_the_servers_answer,
        tool_form_commands::zit_blast_and_orphans_answer_through_the_server,
        tool_form_commands::zit_no_or_an_uninitialized_index_is_each_commands_no_index_text,
        server_answered_commands::zit_context_affected_and_grep_are_answered_by_the_server_from_the_index_it_picks,
        server_answered_commands::zit_without_an_initialized_index_each_command_says_so,
        symbol_folder_line::zit_symbol_folder_line,
        affected_route::zit_affected_reads_the_piped_stdin_only_under_the_stdin_flag,
        affected_held_build::zit_affected_during_a_held_job_carries_the_incomplete_index_line,
        first_build_note::zit_a_command_during_a_first_build_answers_the_building_note,
        first_build_note::zit_a_command_during_the_body_of_a_first_build_answers_the_building_note,
    ];
}
