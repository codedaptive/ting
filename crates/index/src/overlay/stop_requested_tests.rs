// codechi:test zut
use super::stop_requested::stop_requested;
use std::sync::atomic::AtomicBool;

#[test]
fn stop_requires_a_set_flag() {
    for (flag, expected) in [(None, false), (Some(false), false), (Some(true), true)] {
        assert_eq!(stop_requested(flag.map(AtomicBool::new).as_ref()), expected, "flag={flag:?}");
    }
}
