// codechi:test rit
use queuekit::QueueBackend;

use super::builder_stream::builder_stream;
use super::open_kit::open_kit;
use ::repo_state::git::temp_dir;

#[test]
fn opens_queuekits_table_on_a_new_file_and_again_on_an_existing_one() {
    let dir = temp_dir("queue-open-kit");
    let path = dir.join("q.db");
    let (kit, _) = open_kit(&path).unwrap();
    assert_eq!(kit.backend().pending_count_for_stream(&builder_stream()).unwrap(), 0);
    drop(kit);
    let (again, _) = open_kit(&path).unwrap();
    assert!(again.backend().in_flight().unwrap().is_empty());
}
