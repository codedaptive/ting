// codechi:test zut
use std::time::{Duration, Instant};

use super::RequestInbox;

#[test]
fn requests_preserve_the_idle_deadline_but_exit_waits_for_every_batch() {
    let mut inbox = RequestInbox::default();
    let limit = Duration::from_secs(60);
    let now = Instant::now();
    let deadline = now + limit;
    let mut batches = Vec::new();
    assert_eq!(inbox.remaining(true, now, limit, Duration::ZERO), Some(limit));
    assert!(inbox.forward("first".into(), |lines, done| batches.push((lines, done))));
    assert_eq!(
        inbox.remaining(true, now + Duration::from_secs(59), limit, Duration::ZERO),
        Some(Duration::from_secs(1))
    );
    assert_eq!(inbox.remaining(true, deadline, limit, Duration::ZERO), None);
    assert!(inbox.forward("second".into(), |lines, done| batches.push((lines, done))));
    assert_eq!(inbox.remaining(true, deadline, limit, Duration::ZERO), None);
    let (lines, done) = batches.pop().unwrap();
    assert_eq!(lines.try_recv().unwrap(), "second");
    done.send(()).unwrap();
    assert_eq!(inbox.remaining(true, deadline, limit, Duration::ZERO), None);
    let (lines, done) = batches.pop().unwrap();
    assert_eq!(lines.try_recv().unwrap(), "first");
    done.send(()).unwrap();
    assert_eq!(inbox.remaining(true, deadline, limit, Duration::ZERO), Some(Duration::ZERO));
}
