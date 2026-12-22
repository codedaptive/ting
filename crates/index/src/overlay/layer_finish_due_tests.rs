// codechi:test zut
use super::layer_finish_due::layer_finish_due;
use crate::engine::engine_test_support::empty_sync_result;
use std::sync::atomic::AtomicBool;

#[test]
fn only_success_without_a_stop_can_finish() {
    for (success, cancelled, flag, expected) in [
        (true, false, None, true),
        (true, false, Some(false), true),
        (true, false, Some(true), false),
        (true, true, None, false),
        (false, false, Some(false), false),
    ] {
        let mut result = empty_sync_result(0);
        result.success = success;
        result.cancelled = cancelled;
        assert_eq!(
            layer_finish_due(&result, flag.map(AtomicBool::new).as_ref()),
            expected,
            "success={success}, cancelled={cancelled}, flag={flag:?}"
        );
    }
}
