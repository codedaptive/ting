//! The proxy an MCP host spawns (`serve --mcp`, spec item 2): it finds or starts the machine server, checks it
//! runs this version, answers the handshake itself, pipes every other message to it, answers each call with
//! an error saying why while no server serves the session (it never opens an index itself), and ends with its host (stdin closed, or the parent-pid watchdog). Its search for the
//! server (`reach_server`) also serves the CLI's control client, which is told why when it fails (`ReachFailure`).

#[cfg(unix)]
mod close_fds_on_exec;
pub mod connect_with_hello;
pub mod connect_with_hello_line;
pub mod current_parent_pid;
mod daemon_retry;
mod held_port;
mod held_port_clock;
mod keep_link;
mod link_send;
mod link_state;
pub mod parse_daemon_retry;
pub mod parse_host_ppid;
pub mod ppid_poll;
mod proxy_link;
mod proxy_link_attach;
mod proxy_link_close;
mod proxy_link_fail;
mod proxy_link_heartbeat;
mod proxy_link_is_closed;
mod proxy_link_new;
mod proxy_link_route;
mod proxy_link_serve_offline;
mod proxy_link_wait_while_attached;
mod proxy_link_write_line;
pub mod reach_failure;
mod reach_failure_display;
pub mod reach_server;
mod read_server_hello;
mod retry_held_port;
pub mod run_proxy;
mod server_candidates;
mod server_connect;
mod server_hello_timeout;
pub mod spawn_detached_server;
pub mod spawn_ppid_watchdog;
pub mod supervision_lost_reason;
#[cfg(unix)]
pub(crate) use close_fds_on_exec::close_fds_on_exec;
pub use connect_with_hello::connect_with_hello;
pub use connect_with_hello_line::connect_with_hello_line;
pub use current_parent_pid::current_parent_pid;
pub use daemon_retry::DaemonRetry;
pub use held_port::HeldPort;
pub use keep_link::keep_link;
pub use parse_daemon_retry::parse_daemon_retry;
pub use parse_host_ppid::parse_host_ppid;
pub use ppid_poll::ppid_poll;
pub use proxy_link::ProxyLink;
pub use reach_failure::ReachFailure;
pub use reach_server::reach_server;
pub use read_server_hello::read_server_hello;
pub use run_proxy::run_proxy;
pub use server_candidates::server_candidates;
pub use server_connect::ServerConnect;
pub use server_hello_timeout::SERVER_HELLO_TIMEOUT;
pub use spawn_detached_server::spawn_detached_server;
pub use spawn_ppid_watchdog::spawn_ppid_watchdog;
pub use supervision_lost_reason::supervision_lost_reason;
use link_send::link_send;
use link_state::LinkState;
use link_state::LinkStatus;
#[cfg(test)]
mod test_out;
#[cfg(all(unix, test))]
mod close_fds_on_exec_tests;
#[cfg(test)]
mod connect_with_hello_tests;
#[cfg(test)]
mod connect_with_hello_line_tests;
#[cfg(test)]
mod current_parent_pid_tests;
#[cfg(test)]
mod daemon_retry_tests;
#[cfg(test)]
mod keep_link_tests;
#[cfg(test)]
mod link_send_tests;
#[cfg(test)]
mod link_state_tests;
#[cfg(test)]
mod parse_daemon_retry_tests;
#[cfg(test)]
mod parse_host_ppid_tests;
#[cfg(test)]
mod ppid_poll_tests;
#[cfg(test)]
mod proxy_link_attach_tests;
#[cfg(test)]
mod proxy_link_close_tests;
#[cfg(test)]
mod proxy_link_fail_tests;
#[cfg(test)]
mod proxy_link_heartbeat_tests;
#[cfg(test)]
mod proxy_link_is_closed_tests;
#[cfg(test)]
mod proxy_link_new_tests;
#[cfg(test)]
mod proxy_link_route_tests;
#[cfg(test)]
mod proxy_link_serve_offline_tests;
#[cfg(test)]
mod proxy_link_tests;
#[cfg(test)]
mod proxy_link_wait_while_attached_tests;
#[cfg(test)]
mod proxy_link_write_line_tests;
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
mod server_hello_timeout_tests;
#[cfg(test)]
mod spawn_detached_server_tests;
#[cfg(test)]
mod spawn_ppid_watchdog_tests;
#[cfg(test)]
mod supervision_lost_reason_tests;
