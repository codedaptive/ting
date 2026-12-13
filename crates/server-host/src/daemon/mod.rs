//! The machine server (spec item 1): one server per user state dir, detached from every client, serving each
//! socket connection with a session of its own, and MCP over HTTP on 127.0.0.1 (`crate::http`), over one shared
//! engine. The server itself (lock, socket, accept loop, hellos, state dir, stop signals) is ccsrvlib's
//! (`ccsrv_daemon`), re-exported here with Ting's identity (`TING`) filled in; this module keeps Ting's
//! client hello, its sessions and the parts Ting runs beside the server.
//! Over 150 lines: this bridge declares each file in the folder on its own line and holds no code.

mod client_hello;
mod client_lines;
mod client_lines_buf_read;
mod client_lines_read;
mod client_peers;
mod daemon;
mod daemon_check_install_every;
mod daemon_client_count;
mod daemon_housekeeping;
mod daemon_housekeeping_start;
mod daemon_housekeeping_tick;
mod daemon_install_change;
mod daemon_pinned_pass;
mod daemon_reap_dead_clients;
mod daemon_start;
mod daemon_stop;
mod daemon_sweep_dead_clients_every;
mod forward_client_lines;
mod parse_client_hello_line;
mod pinned_engine;
mod pinned_engine_deps;
mod session_for_peers;
mod ting_connections;
mod ting_state;
mod ting_tool;
pub use ccsrv_daemon::{
    acquire_server_lock, arm_stop_signal, bind_first_usable_socket, clear_stale_server_lock, client_sweep_interval,
    ensure_state_dir, install_changed_reason, install_check_interval, is_older_release, peer_is_dead,
    reap_dead_clients, refresh_server_lock, remove_own_server_lock, state_dir_identity, wait_for_stop_signal,
    DaemonStartError, InstallStamp, LockAcquire, ServerHello, ServerLock, ServerPaths, MAX_HELLO_LINE_BYTES,
};
pub use ccsrv_ipc::{listener_ready, ListenerReadiness, ACCEPT_RETRY};
pub use client_hello::ClientHello;
pub use client_peers::ClientPeers;
pub use daemon::Daemon;
pub use parse_client_hello_line::parse_client_hello_line;
pub use session_for_peers::session_for_peers;
pub use ting_connections::TingConnections;
pub use ting_state::{default_state_dir, install_changed_line, state_dir};
pub use ting_tool::TING;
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
mod forward_client_lines_tests;
#[cfg(test)]
mod parse_client_hello_line_tests;
#[cfg(test)]
mod pinned_engine_deps_tests;
#[cfg(test)]
mod pinned_engine_tests;
#[cfg(test)]
mod session_for_peers_tests;
#[cfg(test)]
mod ting_connections_tests;
