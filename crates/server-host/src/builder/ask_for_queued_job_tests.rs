use super::ask_for_queued_job;
use super::test_builder::RecordingBuilder;
use std::path::{Path, PathBuf};

#[test]
fn zut_ask_for_queued_job_targets_the_named_folder() {
    let builder = RecordingBuilder::default();
    ask_for_queued_job(&builder, Path::new("/r"), Some(".custom"));
    assert_eq!(*builder.queue_reads.lock().unwrap(), [(PathBuf::from("/r"), Some(".custom".to_owned()), true)]);
}
