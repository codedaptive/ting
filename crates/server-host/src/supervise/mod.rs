pub mod kill_wedged_process;

#[cfg(not(unix))]
pub use ccsrv_daemon::supervise::taskkill_process;
pub use ccsrv_daemon::supervise::{
    arm_startup_alarm, liveness_timeout, spawn_liveness_watchdog, startup_handshake_timeout, HeardInput,
};
pub use kill_wedged_process::kill_wedged_process;

#[cfg(test)]
mod arm_startup_alarm_tests;
#[cfg(test)]
mod heard_input_buf_read_tests;
#[cfg(test)]
mod heard_input_read_tests;
#[cfg(test)]
mod heard_input_tests;
#[cfg(test)]
mod kill_wedged_process_tests;
#[cfg(test)]
mod liveness_timeout_tests;
#[cfg(test)]
mod spawn_liveness_watchdog_tests;
#[cfg(test)]
mod startup_handshake_timeout_tests;
#[cfg(all(test, not(unix)))]
mod taskkill_process_tests;
