// codechi:test rit
use super::install_liveness_watchdog;
use ::cli_support::ServeEnv;
use ::host_lock::fault_log::RecordingFaultLog;
use std::sync::Arc;

#[test]
fn opted_out_starts_nothing_and_otherwise_starts_one() {
    let state = std::path::Path::new("/state");
    let faults = Arc::new(RecordingFaultLog::default());
    let off = ServeEnv {
        no_watchdog: Some("1".into()),
        ..ServeEnv::default()
    };
    assert!(!install_liveness_watchdog(&off, state, faults.clone(), || panic!(
        "beat while opted out"
    )));
    assert!(install_liveness_watchdog(&ServeEnv::default(), state, faults, || {}));
}
