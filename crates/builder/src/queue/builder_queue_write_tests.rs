// codechi:test zit
use queuekit::QueueBackend;

use super::queue_test_support::{job, open_queue};
use super::JobKind;

#[test]
fn a_written_job_is_in_the_file_and_waits_only_once_claimed() {
    let (_dir, _clock, mut queue) = open_queue("write");
    assert_eq!(queue.write(job("aa", JobKind::Open, "/r")).unwrap(), "aa");
    assert_eq!(queue.kit.backend().pending_count().unwrap(), 1, "the row is in the file");
    assert!(queue.state().waiting.is_empty(), "not claimed yet");
    queue.intake().unwrap();
    assert_eq!(queue.state().waiting, [job("aa", JobKind::Open, "/r")]);
}
