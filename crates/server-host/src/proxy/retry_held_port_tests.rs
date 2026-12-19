use super::held_port_clock::HeldPortClock;
use super::retry_held_port::retry_held_port;
use super::{HeldPort, ReachFailure};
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
    held: HeldPort,
    probe: HttpProbe,
    socket_answers_on_attempt: Option<u32>,
    expect_error: Option<&'static str>,
    expect_attempts: u32,
    expect_waited: Duration,
}

#[test]
fn retry_held_port_reaches_the_socket_within_the_bound_and_reports_port_held_after_it() {
    let ting = "cannot reach or start the Ting server: a Ting server holds port 63091 but this process cannot \
                reach its socket; nothing started.";
    let other = "cannot reach or start the Ting server: port 63091 is held by a process that does not answer as a \
                 Ting server; nothing started.";
    let rows = [
        Row {
            name: "socket refused at first, port's Ting server serves, socket answers on the third try",
            held: HeldPort::RetrySocket,
            probe: HttpProbe::Serves { pid: 35016 },
            socket_answers_on_attempt: Some(3),
            expect_error: None,
            expect_attempts: 3,
            expect_waited: Duration::from_millis(50),
        },
        Row {
            name: "port's Ting server serves, socket never answers: port held only after the 30 s bound",
            held: HeldPort::RetrySocket,
            probe: HttpProbe::Serves { pid: 35016 },
            socket_answers_on_attempt: None,
            expect_error: Some(ting),
            expect_attempts: 1200,
            expect_waited: Duration::from_millis(29_975),
        },
        Row {
            name: "holder is not a Ting server: port held at once",
            held: HeldPort::RetrySocket,
            probe: HttpProbe::Other,
            socket_answers_on_attempt: None,
            expect_error: Some(other),
            expect_attempts: 0,
            expect_waited: Duration::ZERO,
        },
        Row {
            name: "botlink can use the Ting server over HTTP immediately",
            held: HeldPort::Report,
            probe: HttpProbe::Serves { pid: 35016 },
            socket_answers_on_attempt: None,
            expect_error: Some(ting),
            expect_attempts: 0,
            expect_waited: Duration::ZERO,
        },
        Row {
            name: "botlink cannot use a non-Ting holder",
            held: HeldPort::Report,
            probe: HttpProbe::Other,
            socket_answers_on_attempt: None,
            expect_error: Some(other),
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
        let result = retry_held_port(63091, row.held, Duration::from_millis(25), &probe, &clock, &mut attempt);
        assert_eq!(probed.get(), 63091, "{}", row.name);
        assert_eq!(attempts.get(), row.expect_attempts, "{}", row.name);
        assert_eq!(clock.waited.get(), row.expect_waited, "{}", row.name);
        assert_eq!(
            result.map_err(|error| error.to_string()),
            row.expect_error.map_or(Ok("stream"), |message| Err(message.to_owned())),
            "{}",
            row.name
        );
    }
}
