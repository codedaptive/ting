// codechi:test zut
use super::WriterLockInfo;
use serde_json::json;

#[test]
fn uses_the_forks_keys_and_leaves_out_what_it_lacks() {
    let info = WriterLockInfo {
        pid: 5,
        mode: "builder".into(),
        started_at: 9,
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
