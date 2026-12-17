// codechi:test rit
//! Named-folder lock records are judged against their PID and the selected database identity.

use host_lock::writer::read_index_identity_at_database;
use repo_state::git::temp_dir;
use store::location::database_path_in;

use super::read_writer_lock_in;

#[test]
fn read_writer_lock_in_judges_a_named_folder_record_as_host_lock_does() {
    let root = temp_dir("read-lock-in");
    let canonical = std::fs::canonicalize(&root).unwrap();
    std::fs::create_dir(canonical.join("cg-alt")).unwrap();
    let db = database_path_in(&root, Some("cg-alt"));
    std::fs::write(&db, "selected db").unwrap();
    let identity = read_index_identity_at_database(&db).unwrap();
    let pid = std::process::id();
    let this_root = format!(
        r#"{{"pid":4242,"mode":"test","startedAt":1,"root":"{}"}}"#,
        canonical.display()
    );
    let copied =
        format!(r#"{{"pid":{pid},"mode":"test","root":"/elsewhere","dirId":"9:9","dbId":"9:8"}}"#);
    let matching = format!(
        r#"{{"pid":{pid},"mode":"test","root":"/elsewhere","dirId":"9:9","dbId":"{}"}}"#,
        identity.db_id
    );
    let reused = format!(r#"{{"pid":{pid},"mode":"test","pidStart":"another start"}}"#);
    let rows = [
        ("this root", Some(this_root), Some(4242)),
        (
            "another root",
            Some(r#"{"pid":4242,"mode":"test","root":"/elsewhere"}"#.into()),
            Some(4242),
        ),
        ("copied", Some(copied), None),
        ("named database identity", Some(matching), Some(pid)),
        ("reused pid", Some(reused), None),
        (
            "no root",
            Some(r#"{"pid":4242,"mode":"test"}"#.into()),
            Some(4242),
        ),
        ("not a record", Some("4242".into()), None),
        ("no file", None, None),
    ];
    let path = canonical.join("cg-alt/writer.pid");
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
