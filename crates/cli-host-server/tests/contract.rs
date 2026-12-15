#[path = "cases/test_out.rs"]
mod test_out;
#[path = "cases/builder_command_tests.rs"]
mod builder_command_tests;
#[path = "cases/daemon_command_tests.rs"]
mod daemon_command_tests;
#[path = "cases/install_liveness_watchdog_tests.rs"]
mod install_liveness_watchdog_tests;
#[path = "cases/install_ppid_watchdog_tests.rs"]
mod install_ppid_watchdog_tests;
#[path = "cases/parse_serve_args_tests.rs"]
mod parse_serve_args_tests;
#[path = "cases/run_server_process_tests.rs"]
mod run_server_process_tests;
#[path = "cases/serve_command_tests.rs"]
mod serve_command_tests;
#[path = "cases/serve_through_server_tests.rs"]
mod serve_through_server_tests;
#[path = "cases/stop_within_tests.rs"]
mod stop_within_tests;
#[path = "cases/worktree_hook_command_tests.rs"]
mod worktree_hook_command_tests;

static MEASUREMENTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
