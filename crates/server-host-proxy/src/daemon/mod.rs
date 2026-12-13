//! The server identity and the launch settings its clients send.

mod client_hello;
mod client_peers;
mod parse_client_hello_line;
mod ting_state;
mod ting_tool;
pub use ccsrv_daemon::{
    acquire_server_lock, arm_stop_signal, bind_first_usable_socket, clear_stale_server_lock,
    client_sweep_interval, ensure_state_dir, install_changed_reason, install_check_interval, is_older_release,
    peer_is_dead, reap_dead_clients, refresh_server_lock, remove_own_server_lock, state_dir_identity,
    wait_for_stop_signal, DaemonStartError, InstallStamp, LockAcquire, ServerHello, ServerLock, ServerPaths,
    MAX_HELLO_LINE_BYTES,
};
pub use ccsrv_ipc::{listener_ready, ListenerReadiness, ACCEPT_RETRY};
pub use client_hello::ClientHello;
pub use client_peers::ClientPeers;
pub use parse_client_hello_line::parse_client_hello_line;
pub use ting_state::{default_state_dir, install_changed_line, state_dir};
pub use ting_tool::TING;
