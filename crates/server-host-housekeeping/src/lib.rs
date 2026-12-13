//! Release vanished indexes and keep the user's pinned projects open.

mod daemon_housekeeping;
pub mod housekeeping;
mod pinned_engine;

pub use daemon_housekeeping::DaemonHousekeeping;
use server_host_pinned::pinned_open;
use server_host_session::engine;
