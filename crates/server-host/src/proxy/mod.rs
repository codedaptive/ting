pub mod connect_with_hello;
pub mod connect_with_hello_line;
#[cfg(any(windows, test))]
mod capture_handles;
#[cfg(test)]
mod capture_handles_tests;
#[cfg(windows)]
mod detach_capture_handles;
mod held_port;
mod held_port_clock;
mod proxy_link;
mod proxy_link_new;
pub mod reach_failure;
mod reach_failure_display;
pub mod reach_server;
mod read_server_hello;
mod retry_held_port;
pub mod run_proxy;
mod server_candidates;
mod server_hello_from;
pub mod spawn_detached_server;

pub use ccsrv_relay::{
    current_parent_pid, keep_link, parse_daemon_retry, parse_host_ppid, ppid_poll,
    spawn_ppid_watchdog, supervision_lost_reason, DaemonRetry, ServerConnect, SERVER_HELLO_TIMEOUT,
};
pub use server_candidates::server_candidates;
pub use connect_with_hello::connect_with_hello;
pub use connect_with_hello_line::connect_with_hello_line;
pub use held_port::HeldPort;
pub use proxy_link::ProxyLink;
pub use reach_failure::ReachFailure;
pub use reach_server::reach_server;
pub use read_server_hello::read_server_hello;
pub use run_proxy::run_proxy;
pub use spawn_detached_server::spawn_detached_server;

#[cfg(test)]
mod test_out;
#[cfg(test)]
mod connect_with_hello_tests;
#[cfg(test)]
mod connect_with_hello_line_tests;
#[cfg(test)]
mod current_parent_pid_tests;
#[cfg(test)]
mod daemon_retry_tests;
#[cfg(all(test, unix))]
mod keep_link_tests;
#[cfg(test)]
mod parse_daemon_retry_tests;
#[cfg(test)]
mod parse_host_ppid_tests;
#[cfg(test)]
mod ppid_poll_tests;
#[cfg(test)]
mod proxy_link_attach_tests;
#[cfg(test)]
mod proxy_link_heartbeat_tests;
#[cfg(test)]
mod proxy_link_is_closed_tests;
#[cfg(test)]
mod proxy_link_tests;
#[cfg(test)]
mod proxy_link_wait_while_attached_tests;
#[cfg(test)]
mod reach_failure_display_tests;
#[cfg(test)]
mod reach_server_tests;
#[cfg(test)]
mod read_server_hello_tests;
#[cfg(test)]
mod retry_held_port_tests;
#[cfg(test)]
mod run_proxy_tests;
#[cfg(test)]
mod server_candidates_tests;
#[cfg(test)]
mod server_connect_tests;
#[cfg(test)]
mod server_hello_from_tests;
#[cfg(test)]
mod server_hello_timeout_tests;
#[cfg(test)]
mod spawn_detached_server_tests;
#[cfg(test)]
mod spawn_ppid_watchdog_tests;
#[cfg(test)]
mod supervision_lost_reason_tests;
