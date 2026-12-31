// codechi:test zut
use std::sync::atomic::AtomicBool;

#[test]
fn stop_requested() {
    for (flag, expected) in [(None, false), (Some(false), false), (Some(true), true)] {
        assert_eq!(crate::stop_requested(flag.map(AtomicBool::new).as_ref()), expected, "{flag:?}");
    }
}
