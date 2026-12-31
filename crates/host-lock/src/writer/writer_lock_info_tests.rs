// codechi:test zut
use super::WriterLockInfo;
use serde_json::json;

#[test]
fn uses_the_forks_keys_and_leaves_out_what_it_lacks() {
    let info = WriterLockInfo {
        pid: 5,
        mode: "builder".into(),
        started_at: 9,
        state_dir: None,
        ready: Some(false),
        root: Some("/p".into()),
        dir_id: None,
        db_id: None,
        pid_start: Some("t".into()),
    };
    assert_eq!(
        serde_json::to_value(&info).unwrap(),
        json!({"pid": 5, "mode": "builder", "startedAt": 9, "ready": false, "root": "/p", "pidStart": "t"})
    );
}

#[test]
fn decodes_writer_state_dir_from_new_and_legacy_records() {
    for (record, expected) in [
        (json!({"pid": 5, "mode": "builder", "stateDir": "/s"}), Some("/s")),
        (json!({"pid": 5, "mode": "builder"}), None),
    ] {
        let info: WriterLockInfo = serde_json::from_value(record).unwrap();
        assert_eq!(info.state_dir.as_deref(), expected, "{expected:?}");
    }
}
