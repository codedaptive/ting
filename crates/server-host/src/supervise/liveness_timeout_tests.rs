// codechi:test zut
use super::liveness_timeout;
use std::time::Duration;

#[test]
fn a_minute_unless_set_and_off_when_opted_out() {
    let minute = Some(Duration::from_secs(60));
    assert_eq!(liveness_timeout(None, None), minute);
    assert_eq!(liveness_timeout(None, Some("0")), minute);
    assert_eq!(liveness_timeout(None, Some("x")), minute);
    assert_eq!(
        liveness_timeout(None, Some("2500")),
        Some(Duration::from_millis(2500))
    );
    for off in ["1", "true", " YES ", "on"] {
        assert_eq!(liveness_timeout(Some(off), None), None, "{off}");
    }
    for on in ["", "0", "no", "off"] {
        assert_eq!(liveness_timeout(Some(on), None), minute, "{on}");
    }
}
