// codechi:test zut
use super::install_ppid_watchdog;
use ::cli_support::ServeEnv;

#[test]
fn an_unknown_parent_init_without_a_host_or_a_zero_poll_starts_nothing() {
    // A watchdog started here would exit the test binary with status 0 once it polled, which a test run
    // could not tell from success; so only cases that must start nothing are tried, and each must say so.
    assert!(!install_ppid_watchdog(&ServeEnv::default()));
    assert!(!install_ppid_watchdog(&ServeEnv {
        parent_pid: 1,
        ..ServeEnv::default()
    }));
    assert!(!install_ppid_watchdog(&ServeEnv {
        parent_pid: std::process::id(),
        ppid_poll: Some("0".into()),
        ..ServeEnv::default()
    }));
}
