use super::{probe_lock_endpoint, EndpointProbe};
use crate::daemon::ServerLock;
use std::time::Duration;

pub fn probe_server_identity(lock: &ServerLock, timeout: Duration) -> bool {
    probe_lock_endpoint(lock, timeout) == EndpointProbe::Proven
}
