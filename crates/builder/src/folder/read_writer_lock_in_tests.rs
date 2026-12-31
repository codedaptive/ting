// codechi:test rit
#[cfg(unix)]
use host_lock::writer::read_index_identity_at_database;
use repo_state::git::temp_dir;
use store::location::database_path_in;

use super::read_writer_lock_in;

#[test]
fn read_writer_lock_in_judges_a_named_folder_record_as_host_lock_does() {
    let root = temp_dir("read-lock-in");
    std::fs::create_dir(root.join("cg-alt")).unwrap();
    let db = database_path_in(&root, Some("cg-alt"));
    std::fs::write(&db, "selected db").unwrap();
    let this_root = serde_json::json!({
        "pid": 4242,
        "mode": "test",
        "startedAt": 1,
        "root": root.to_str().unwrap(),
    })
    .to_string();
    #[cfg(unix)]
    let identity = read_index_identity_at_database(&db).unwrap();
    #[cfg(unix)]
    let pid = std::process::id();
    #[cfg(unix)]
    let copied =
        format!(r#"{{"pid":{pid},"mode":"test","root":"/elsewhere","dirId":"9:9","dbId":"9:8"}}"#);
    #[cfg(unix)]
    let matching = format!(
        r#"{{"pid":{pid},"mode":"test","root":"/elsewhere","dirId":"9:9","dbId":"{}"}}"#,
        identity.db_id
    );
    #[cfg(unix)]
    let reused = format!(r#"{{"pid":{pid},"mode":"test","pidStart":"another start"}}"#);
    let rows = [
        ("this root", Some(this_root), Some(4242)),
        (
            "another root",
            Some(r#"{"pid":4242,"mode":"test","root":"/elsewhere"}"#.into()),
            Some(4242),
        ),
        #[cfg(unix)]
        ("copied", Some(copied), None),
        #[cfg(unix)]
        ("named database identity", Some(matching), Some(pid)),
        #[cfg(unix)]
        ("reused pid", Some(reused), None),
        (
            "no root",
            Some(r#"{"pid":4242,"mode":"test"}"#.into()),
            Some(4242),
        ),
        ("not a record", Some("4242".into()), None),
        ("no file", None, None),
    ];
    let path = root.join("cg-alt/writer.pid");
    for (name, record, expected) in rows {
        let _ = std::fs::remove_file(&path);
        if let Some(record) = record {
            std::fs::write(&path, record).unwrap();
        }
        assert_eq!(
            read_writer_lock_in(&root, Some("cg-alt"), "writer.pid").map(|holder| holder.pid),
            expected,
            "{name}"
        );
    }
}
