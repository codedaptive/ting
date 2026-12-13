//! The machine server (spec item 1): one server per user state dir, detached from every client, serving each
//! socket connection with a session of its own, and MCP over HTTP on 127.0.0.1 (`crate::http`), over one shared
//! engine. The server itself (lock, socket, accept loop, hellos, state dir, stop signals) is ccsrvlib's
//! (`ccsrv_daemon`), re-exported here with Ting's identity (`TING`) filled in; this module keeps Ting's
//! client hello, its sessions and the parts Ting runs beside the server.

mod daemon;
mod daemon_pinned_pass;
mod daemon_start;
mod daemon_stop;
pub use daemon::Daemon;
pub use server_host_transport::daemon::*;
