// codechi:test zut
use super::measurement_stop::MeasurementStop;

#[test]
fn stop_is_monotonic() {
    let stop = MeasurementStop::default();
    assert!(!stop.requested());
    stop.request();
    stop.request();
    assert!(stop.requested());
}
