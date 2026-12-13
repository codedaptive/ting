//! Scope HTTP and local connections with the settings each client supplied.

pub mod daemon;
pub mod http;

use ccsrv_ipc as local_ipc;
use server_host_maintenance::maintenance;
use server_host_session::{engine, protocol};
