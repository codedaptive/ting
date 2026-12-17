// codechi:test zit
use super::test_project::project;
use super::{decode_writer_lock, WriterLockInfo};

#[test]
fn decodes_a_record_and_drops_a_broken_or_foreign_one() {
    let (_tmp, root) = project("decode", "p");
    let info = WriterLockInfo::stamped(&root, "seed", 3);
    let raw = serde_json::to_string(&info).unwrap();
    assert_eq!(decode_writer_lock(&raw, None), Some(info.clone()));
    assert_eq!(decode_writer_lock(&raw, Some(&root)), Some(info.clone()));
    assert_eq!(decode_writer_lock("{\"pid\": 1}", None), None);
    assert_eq!(decode_writer_lock("nope", None), None);
    let old = decode_writer_lock("{\"pid\": 4, \"mode\": \"rebuild\"}", None).unwrap();
    assert_eq!((old.pid, old.started_at, old.root), (4, 0, None));
    let mut reused = info;
    reused.pid_start = Some("another start".into());
    let raw = serde_json::to_string(&reused).unwrap();
    assert_eq!(decode_writer_lock(&raw, Some(&root)), None);
}
