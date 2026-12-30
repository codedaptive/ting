// codechi:test rit
use super::log_tail::log_tail;
use std::path::Path;
use std::time::SystemTime;

#[cfg_attr(not(unix), allow(unused_variables, unused_mut))]
pub(super) fn timeout_evidence(state: Option<&Path>, since: SystemTime) -> String {
    let mut evidence = String::new();
    #[cfg(unix)]
    if let Some(state) = state {
        let stop = || crate::server::stop_servers::stop_servers_of(state, since);
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(stop)).is_err() {
            evidence.push_str("server cleanup failed\n");
        }
    }
    evidence.push_str(&log_tail(state));
    evidence
}
