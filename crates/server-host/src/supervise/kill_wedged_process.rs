use crate::daemon::TING;
use std::time::Duration;

pub fn kill_wedged_process(pid: u32, stalled: Duration) {
    ccsrv_daemon::supervise::kill_wedged_process(&TING, pid, stalled)
}
