//! The machine server (spec item 1): one server per user state dir, detached from every client, serving each
//! socket connection with a session of its own, and MCP over HTTP on 127.0.0.1 (`crate::http`), over one shared
//! engine. Its lock, socket, log and HTTP port record live in the state dir; a socket connection starts with
//! the server hello and the optional client hello.
//! Over 150 lines: this bridge declares each file in the folder on its own line and holds no code.

mod accept_connections;
mod accept_retry;
mod accepting;
mod acquire_server_lock;
pub mod arm_stop_signal;
mod bind_first_usable_socket;
pub mod clear_stale_server_lock;
mod clear_dead_pid_files;
pub use clear_dead_pid_files::clear_dead_pid_files;
mod client_entry;
mod client_hello;
mod client_lines;
mod client_lines_buf_read;
mod client_lines_read;
mod client_peers;
pub mod client_sweep_interval;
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
mod daemon_start_error;
mod daemon_start_error_display;
mod daemon_stop;
mod daemon_sweep_dead_clients_every;
mod default_state_dir;
pub mod end_by_repeated_stop_signal;
pub mod ensure_state_dir;
mod forward_client_lines;
mod idle_exit_reason;
mod is_older_release;
mod listener_ready;
mod listener_readiness;
#[cfg(unix)]
mod listener_readiness_fd;
#[cfg(windows)]
mod listener_readiness_tcp;
mod install_changed_line;
mod install_changed_reason;
mod install_check_interval;
mod install_stamp;
mod install_stamp_read;
mod lock_acquire;
mod lock_ignoring_poison;
mod max_hello_line_bytes;
mod parse_client_hello_line;
mod peer_is_dead;
mod pinned_engine;
mod pinned_engine_deps;
mod read_client_hello;
mod reap_dead_clients;
mod refresh_server_lock;
mod remove_own_server_lock;
pub mod repeated_stop_signal;
mod serve_connection;
mod server_hello;
mod server_lock;
mod server_lock_decode;
mod server_lock_encode;
mod server_paths;
mod server_paths_for_state_dir;
mod session_for_peers;
mod session_start;
pub mod state_dir;
mod state_dir_identity;
#[cfg(unix)]
mod stop_signal_handler;
pub mod wait_for_stop_signal;
pub use accept_connections::accept_connections;
pub use accept_retry::ACCEPT_RETRY;
pub use accepting::Accepting;
pub use acquire_server_lock::acquire_server_lock;
pub use arm_stop_signal::arm_stop_signal;
pub use bind_first_usable_socket::bind_first_usable_socket;
pub use clear_stale_server_lock::clear_stale_server_lock;
pub use client_entry::ClientEntry;
pub use client_hello::ClientHello;
pub use client_peers::ClientPeers;
pub use client_sweep_interval::client_sweep_interval;
pub use daemon::Daemon;
pub use daemon_start_error::DaemonStartError;
pub use default_state_dir::default_state_dir;
pub use end_by_repeated_stop_signal::end_by_repeated_stop_signal;
pub use ensure_state_dir::ensure_state_dir;
pub use idle_exit_reason::idle_exit_reason;
pub use is_older_release::is_older_release;
pub use install_changed_line::install_changed_line;
pub use install_changed_reason::install_changed_reason;
pub use install_check_interval::install_check_interval;
pub use install_stamp::InstallStamp;
pub use listener_ready::listener_ready;
pub use listener_readiness::ListenerReadiness;
pub use lock_acquire::LockAcquire;
pub(crate) use lock_ignoring_poison::lock_ignoring_poison;
pub use max_hello_line_bytes::MAX_HELLO_LINE_BYTES;
pub use parse_client_hello_line::parse_client_hello_line;
pub use peer_is_dead::peer_is_dead;
pub use read_client_hello::read_client_hello;
pub use reap_dead_clients::reap_dead_clients;
pub use refresh_server_lock::refresh_server_lock;
pub use remove_own_server_lock::remove_own_server_lock;
pub use repeated_stop_signal::repeated_stop_signal;
pub use serve_connection::serve_connection;
pub use server_hello::ServerHello;
pub use server_lock::ServerLock;
pub use server_paths::ServerPaths;
pub use session_for_peers::session_for_peers;
pub use state_dir::state_dir;
pub use state_dir_identity::state_dir_identity;
pub use wait_for_stop_signal::wait_for_stop_signal;
#[cfg(test)]
mod accept_connections_tests;
#[cfg(test)]
mod accepting_tests;
#[cfg(test)]
mod acquire_server_lock_tests;
#[cfg(test)]
mod bind_first_usable_socket_tests;
#[cfg(test)]
mod clear_stale_server_lock_tests;
#[cfg(test)]
mod client_entry_tests;
#[cfg(test)]
mod client_hello_tests;
#[cfg(test)]
mod client_lines_buf_read_tests;
#[cfg(test)]
mod client_lines_read_tests;
#[cfg(test)]
mod client_peers_tests;
#[cfg(test)]
mod client_sweep_interval_tests;
#[cfg(test)]
mod daemon_client_count_tests;
#[cfg(test)]
mod daemon_housekeeping_tests;
#[cfg(test)]
mod daemon_housekeeping_start_tests;
#[cfg(test)]
mod daemon_housekeeping_tick_tests;
#[cfg(test)]
mod daemon_pinned_pass_tests;
#[cfg(test)]
mod daemon_pinned_pass_failed_open_tests;
#[cfg(test)]
mod daemon_reap_dead_clients_tests;
#[cfg(test)]
mod daemon_start_error_display_tests;
#[cfg(test)]
mod daemon_start_error_tests;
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
mod idle_exit_reason_tests;
#[cfg(test)]
mod ensure_state_dir_tests;
#[cfg(test)]
mod forward_client_lines_tests;
#[cfg(test)]
mod is_older_release_tests;
#[cfg(test)]
mod listener_ready_tests;
#[cfg(test)]
mod lock_acquire_tests;
#[cfg(test)]
mod lock_ignoring_poison_tests;
#[cfg(test)]
mod max_hello_line_bytes_tests;
#[cfg(test)]
mod parse_client_hello_line_tests;
#[cfg(test)]
mod peer_is_dead_tests;
#[cfg(test)]
mod pinned_engine_tests;
#[cfg(test)]
mod pinned_engine_deps_tests;
#[cfg(test)]
mod read_client_hello_tests;
#[cfg(test)]
mod reap_dead_clients_tests;
#[cfg(test)]
mod refresh_server_lock_tests;
#[cfg(test)]
mod remove_own_server_lock_tests;
#[cfg(test)]
mod serve_connection_tests;
#[cfg(test)]
mod server_hello_tests;
#[cfg(test)]
mod server_lock_decode_tests;
#[cfg(test)]
mod server_lock_encode_tests;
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
mod state_dir_identity_tests;
#[cfg(test)]
mod state_dir_tests;
#[cfg(test)]
mod install_changed_reason_tests;
#[cfg(test)]
mod install_stamp_read_tests;
#[cfg(test)]
mod install_changed_line_tests;
#[cfg(test)]
mod install_check_interval_tests;
#[cfg(test)]
mod daemon_check_install_every_tests;
#[cfg(test)]
mod wait_for_stop_signal_tests;
