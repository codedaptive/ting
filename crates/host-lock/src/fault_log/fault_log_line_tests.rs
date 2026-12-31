// codechi:test zut
use super::{Fault, FaultReason, fault_log_line};
use std::time::Duration;

#[test]
fn writes_one_json_line_with_two_decimal_minutes() {
    for (seconds, folder, expected) in [
        (
            90,
            "/r",
            r#"{"time":"1970-01-01T00:00:00Z","tool":"ccting","version":"1.1.4","reason":"not-ready","folder":"/r","minutes_lost":1.50}"#,
        ),
        (
            0,
            "/r",
            r#"{"time":"1970-01-01T00:00:00Z","tool":"ccting","version":"1.1.4","reason":"not-ready","folder":"/r","minutes_lost":0.00}"#,
        ),
        (
            1,
            "/a\"b\nc\\d",
            r#"{"time":"1970-01-01T00:00:00Z","tool":"ccting","version":"1.1.4","reason":"not-ready","folder":"/a\"b\nc\\d","minutes_lost":0.02}"#,
        ),
    ] {
        let fault = Fault { reason: FaultReason::NotReady, folder: folder.into(), lost: Duration::from_secs(seconds) };
        assert_eq!(fault_log_line(0, "1.1.4", &fault), format!("{expected}\n"));
    }
}
