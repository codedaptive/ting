use super::held_port_clock::HeldPortClock;
use super::retry_held_port::retry_held_port;
use super::ReachFailure;
use crate::http::HttpProbe;
use std::cell::Cell;
use std::time::Duration;

struct StandInClock {
    remaining: Cell<Duration>,
    waited: Cell<Duration>,
}

impl HeldPortClock for StandInClock {
    fn remaining(&self) -> Duration {
        self.remaining.get()
    }

    fn wait(&self, pause: Duration) {
        self.remaining.set(self.remaining.get().saturating_sub(pause));
        self.waited.set(self.waited.get() + pause);
    }
}

struct Row {
    name: &'static str,
    probe: HttpProbe,
    socket_answers_on_attempt: Option<u32>,
    expect_connected: bool,
    expect_attempts: u32,
    expect_waited: Duration,
}

#[test]
fn retry_held_port_reaches_the_socket_within_the_bound_and_reports_port_held_after_it() {
    let rows = [
        Row {
            name: "socket refused at first, port's Ting server serves, socket answers on the third try",
            probe: HttpProbe::Serves { pid: 35016 },
            socket_answers_on_attempt: Some(3),
            expect_connected: true,
            expect_attempts: 3,
            expect_waited: Duration::from_millis(50),
        },
        Row {
            name: "port's Ting server serves, socket never answers: port held only after the 30 s bound",
            probe: HttpProbe::Serves { pid: 35016 },
            socket_answers_on_attempt: None,
            expect_connected: false,
            expect_attempts: 1200,
            expect_waited: Duration::from_millis(29_975),
        },
        Row {
            name: "holder is not a Ting server: port held at once",
            probe: HttpProbe::Other,
            socket_answers_on_attempt: None,
            expect_connected: false,
            expect_attempts: 0,
            expect_waited: Duration::ZERO,
        },
    ];
    for row in rows {
        let clock = StandInClock { remaining: Cell::new(Duration::from_secs(30)), waited: Cell::new(Duration::ZERO) };
        let attempts = Cell::new(0u32);
        let probed = Cell::new(0u16);
        let probe = |port: u16| {
            probed.set(port);
            row.probe
        };
        let mut attempt = || -> Result<Option<&'static str>, ReachFailure> {
            attempts.set(attempts.get() + 1);
            Ok((Some(attempts.get()) == row.socket_answers_on_attempt).then_some("stream"))
        };
        let result = retry_held_port(63091, Duration::from_millis(25), &probe, &clock, &mut attempt);
        assert_eq!(probed.get(), 63091, "{}", row.name);
        assert_eq!(attempts.get(), row.expect_attempts, "{}", row.name);
        assert_eq!(clock.waited.get(), row.expect_waited, "{}", row.name);
        match result {
            Ok(stream) => {
                assert!(row.expect_connected, "{}: connected", row.name);
                assert_eq!(stream, "stream", "{}", row.name);
            }
            Err(error) => {
                assert!(!row.expect_connected, "{}: {error:?}", row.name);
                assert!(matches!(error, ReachFailure::PortHeld { port: 63091 }), "{}: {error:?}", row.name);
                assert_eq!(
                    error.to_string(),
                    "cannot reach or start the Ting server: a Ting server holds port 63091 but this process cannot reach its socket; nothing started.",
                    "{}",
                    row.name
                );
            }
        }
    }
}
