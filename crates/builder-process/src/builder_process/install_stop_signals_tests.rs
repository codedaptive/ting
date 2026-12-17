// codechi:test zut
use super::install_stop_signals::install_stop_signals;

#[test]
fn a_run_starts_without_a_stop_signal() {
    let (handlers, source) = install_stop_signals();
    assert!(!source());
    drop(handlers);
}
