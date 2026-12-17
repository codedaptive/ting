// codechi:test rit
use super::install_liveness_watchdog;
use ::cli_support::ServeEnv;

#[test]
fn opted_out_starts_nothing_and_otherwise_starts_one() {
    let off = ServeEnv {
        no_watchdog: Some("1".into()),
        ..ServeEnv::default()
    };
    assert!(!install_liveness_watchdog(&off, || panic!(
        "beat while opted out"
    )));
    // A heartbeat that never stalls: the 60 s watchdog never fires in this test process.
    assert!(install_liveness_watchdog(&ServeEnv::default(), || {}));
}
