pub mod control;

#[cfg(not(unix))]
use ccsrv_daemon::supervise;
use ccsrv_ipc as local_ipc;
use server_host_proxy::{daemon, proxy};
