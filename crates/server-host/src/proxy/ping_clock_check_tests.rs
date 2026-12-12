use super::{PingCheck, PingClock};
use std::time::{Duration, Instant};

#[test]
fn any_line_answers_a_ping_without_postponing_the_next_one() {
    let base = Instant::now();
    let mut clock = PingClock::new(Duration::from_millis(5), base);
    let first = r#"{"jsonrpc":"2.0","id":"ccting-ping-1","method":"ping"}"#;
    let second = r#"{"jsonrpc":"2.0","id":"ccting-ping-2","method":"ping"}"#;
    for (ms, heard, expected) in [
        (0, false, PingCheck::Wait(Duration::from_millis(5))),
        (5, false, PingCheck::Send(first.into())),
        (7, true, PingCheck::Wait(Duration::from_millis(3))),
        (10, false, PingCheck::Send(second.into())),
        (15, false, PingCheck::Silent("the Ting server stopped answering pings for 5ms".into())),
    ] {
        let now = base + Duration::from_millis(ms);
        if heard {
            clock.heard(now);
        }
        assert_eq!(clock.check(now), expected, "{ms}ms");
    }
}
