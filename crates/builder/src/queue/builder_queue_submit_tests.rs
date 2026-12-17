// codechi:test zit
use queuekit::QueueBackend;

use super::queue_test_support::{job, open_queue};
use super::JobKind;

#[test]
fn writes_the_job_claimed_under_a_rising_stamp() {
    let (_dir, clock, mut queue) = open_queue("submit");
    clock.set(5_000);
    let first = queue.submit(job("aa", JobKind::Open, "/r")).unwrap();
    let second = queue.submit(job("bb", JobKind::Recover, "/r")).unwrap();
    assert_eq!((first.as_str(), second.as_str()), ("aa", "bb"));
    assert_eq!(queue.last_stamp, (5_000, 1), "two jobs in one millisecond");
    let rows = queue.kit.backend().in_flight().unwrap();
    let stamps: Vec<(String, i64, i32)> = rows
        .into_iter()
        .map(|row| (row.id.0, row.submitted_at.physical_time, row.submitted_at.logical_count))
        .collect();
    assert_eq!(stamps, [("aa".into(), 5_000, 0), ("bb".into(), 5_000, 1)]);
    assert_eq!(queue.kit.backend().pending_count().unwrap(), 0, "claimed as written");
    assert_eq!(queue.waiting, [job("aa", JobKind::Open, "/r"), job("bb", JobKind::Recover, "/r")]);
}
