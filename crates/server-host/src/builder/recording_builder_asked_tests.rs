// codechi:test rit
use super::test_builder::RecordingBuilder;
use super::ProjectBuilder;
use std::path::Path;

#[test]
fn asked_is_an_ordered_snapshot_and_keeps_its_existing_request_format() {
    let builder = RecordingBuilder::default();
    builder.ensure(Path::new("/r/src"), Path::new("/r"));
    let mut snapshot = builder.asked();
    snapshot.clear();
    builder.release(Path::new("/r"));
    builder.stop();
    assert_eq!(builder.asked(), ["ensure /r/src /r", "release /r", "stop"]);
}
