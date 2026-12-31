// codechi:test zut
use super::deadline_tests::FakeClock;
use super::Deadline;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn deadline_wait_for() {
    let clock = Arc::new(FakeClock(Mutex::new(Instant::now())));
    for (unbounded, sent, disconnected, expected) in [
        (false, true, false, Some(7)),
        (false, false, false, None),
        (false, false, true, None),
        (true, true, false, Some(7)),
        (true, false, true, None),
    ] {
        let (tx, rx) = mpsc::channel();
        if sent { tx.send(7).unwrap(); }
        let sender = if disconnected { drop(tx); None } else { Some(tx) };
        let deadline = if unbounded { Deadline::unbounded() } else { Deadline::after(clock.clone(), Duration::ZERO) };
        assert_eq!(deadline.wait_for(&rx), expected, "unbounded={unbounded} sent={sent} disconnected={disconnected}");
        drop(sender);
    }
}
