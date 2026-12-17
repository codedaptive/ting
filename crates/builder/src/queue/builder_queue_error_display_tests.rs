// codechi:test zut
use std::path::PathBuf;

use super::BuilderQueueError;

#[test]
fn each_error_is_one_line_naming_what_failed() {
    let busy = BuilderQueueError::Busy { path: PathBuf::from("/s/ccting-builder-queue.db") };
    assert_eq!(busy.to_string(), "another index builder holds the queue at /s/ccting-builder-queue.db");
    let kit = BuilderQueueError::Kit("disk full".into());
    assert_eq!(kit.to_string(), "builder queue: disk full");
    let not_running = BuilderQueueError::NotRunning { id: "ab".into() };
    assert_eq!(not_running.to_string(), "job ab is not the running job");
    let invalid = BuilderQueueError::InvalidPath { path: PathBuf::from("/s/q.db") };
    assert_eq!(invalid.to_string(), "the queue path /s/q.db is not valid UTF-8");
}
