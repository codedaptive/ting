pub mod arm_stop_signal;
mod bind_first_usable_socket;
mod bind_server;
mod clear_dead_pid_files;
pub mod clear_stale_server_lock;
mod client_hello;
mod client_lines;
mod client_lines_buf_read;
mod client_lines_read;
mod client_peers;
mod daemon;
mod daemon_check_install_every;
mod daemon_client_count;
mod daemon_exit_when_idle_every;
mod daemon_housekeeping;
mod daemon_housekeeping_start;
mod daemon_housekeeping_tick;
mod daemon_idle_exit;
mod daemon_install_change;
mod daemon_pinned_pass;
mod daemon_reap_dead_clients;
mod daemon_start;
mod daemon_stop;
mod daemon_stop_requested;
mod daemon_sweep_dead_clients_every;
mod default_state_dir;
pub mod end_by_repeated_stop_signal;
mod forward_client_lines;
mod idle_exit_reason;
mod install_changed_line;
mod parse_client_hello_line;
mod pinned_engine;
mod pinned_engine_deps;
pub mod repeated_stop_signal;
mod serve_connection;
mod server_hello;
mod server_paths;
mod server_paths_for_state_dir;
mod session_for_peers;
mod session_start;
pub mod state_dir;
#[cfg(unix)]
mod stop_signal_handler;
mod ting_connections;
mod ting_tool;
pub mod wait_for_stop_signal;
pub use arm_stop_signal::arm_stop_signal;
pub use bind_first_usable_socket::bind_first_usable_socket;
pub use ccsrv_daemon::{
    acquire_server_lock, client_sweep_interval, ensure_state_dir, install_changed_reason,
    install_check_interval, is_older_release, peer_is_dead, refresh_server_lock,
    remove_own_server_lock, state_dir_identity, DaemonStartError, InstallStamp, LockAcquire,
    ServerLock, MAX_HELLO_LINE_BYTES,
};
pub(crate) use ccsrv_ipc::lock_ignoring_poison;
pub use ccsrv_ipc::{listener_ready, ListenerReadiness, ACCEPT_RETRY};
pub use clear_dead_pid_files::clear_dead_pid_files;
pub use clear_stale_server_lock::clear_stale_server_lock;
pub use client_hello::ClientHello;
pub use client_peers::ClientPeers;
pub use daemon::Daemon;
pub use default_state_dir::default_state_dir;
pub use end_by_repeated_stop_signal::end_by_repeated_stop_signal;
pub use idle_exit_reason::idle_exit_reason;
pub use install_changed_line::install_changed_line;
pub use parse_client_hello_line::parse_client_hello_line;
pub use repeated_stop_signal::repeated_stop_signal;
pub use serve_connection::serve_connection;
pub use server_hello::ServerHello;
pub use server_paths::ServerPaths;
pub use session_for_peers::session_for_peers;
pub use state_dir::state_dir;
pub use ting_tool::TING;
pub use wait_for_stop_signal::wait_for_stop_signal;
#[cfg(test)]
mod bind_first_usable_socket_tests;
#[cfg(test)]
mod clear_stale_server_lock_tests;
#[cfg(test)]
mod client_hello_tests;
#[cfg(test)]
mod client_lines_buf_read_tests;
#[cfg(test)]
mod client_lines_read_tests;
#[cfg(test)]
mod client_peers_tests;
#[cfg(test)]
mod daemon_check_install_every_tests;
#[cfg(test)]
mod daemon_client_count_tests;
#[cfg(test)]
mod daemon_housekeeping_start_tests;
#[cfg(test)]
mod daemon_housekeeping_tests;
#[cfg(test)]
mod daemon_housekeeping_tick_tests;
#[cfg(test)]
mod daemon_pinned_pass_failed_open_tests;
#[cfg(test)]
mod daemon_pinned_pass_tests;
#[cfg(test)]
mod daemon_reap_dead_clients_tests;
#[cfg(test)]
mod daemon_start_tests;
#[cfg(test)]
mod daemon_stop_tests;
#[cfg(test)]
mod daemon_sweep_dead_clients_every_tests;
#[cfg(test)]
mod daemon_tests;
#[cfg(test)]
mod default_state_dir_tests;
#[cfg(test)]
mod forward_client_lines_tests;
#[cfg(test)]
mod idle_exit_reason_tests;
#[cfg(test)]
mod install_changed_line_tests;
#[cfg(test)]
mod parse_client_hello_line_tests;
#[cfg(test)]
mod pinned_engine_deps_tests;
#[cfg(test)]
mod pinned_engine_tests;
#[cfg(test)]
mod serve_connection_tests;
#[cfg(test)]
mod server_hello_tests;
#[cfg(test)]
mod server_lock_tests;
#[cfg(test)]
mod server_paths_for_state_dir_tests;
#[cfg(test)]
mod server_paths_tests;
#[cfg(test)]
mod session_for_peers_tests;
#[cfg(test)]
mod session_start_tests;
#[cfg(test)]
mod state_dir_tests;
#[cfg(test)]
mod wait_for_stop_signal_tests;
