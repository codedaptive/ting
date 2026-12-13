//! Ting's machine server, client control interface and worktree hook.

pub use ccsrv_daemon::supervise;
pub use ccsrv_ipc as local_ipc;
pub use server_host_builder::builder;
pub use server_host_control::control;
pub use server_host_daemon::daemon;
pub use server_host_hook::hook;
pub use server_host_housekeeping::housekeeping;
pub use server_host_maintenance::maintenance;
pub use server_host_pinned::pinned_open;
pub use server_host_proxy::proxy;
pub use server_host_session::{engine, protocol};
pub use server_host_transport::http;
