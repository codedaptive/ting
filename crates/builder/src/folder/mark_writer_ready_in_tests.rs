// codechi:test rit
//! A named-folder writer is marked ready only for this process's current lock record.

use repo_state::git::temp_dir;

use super::mark_writer_ready_in;

#[test]
fn mark_writer_ready_in_marks_only_this_process_record() {
    let own = std::process::id();
    let rows = [
        ("this process", own, "", r#""ready":true"#),
        ("another process", 1, "", r#""ready":false"#),
        (
            "reused pid",
            own,
            r#", "pidStart":"another start""#,
            r#""ready":false"#,
        ),
    ];
    for (name, pid, stamp, ready) in rows {
        let root = temp_dir("ready-in");
        let dir = std::fs::canonicalize(&root).unwrap().join("cg-alt");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("writer.pid"),
            format!(r#"{{"pid":{pid},"mode":"test","startedAt":7,"ready":false{stamp}}}"#),
        )
        .unwrap();
        mark_writer_ready_in(&root, Some("cg-alt")).unwrap();
        let record = std::fs::read_to_string(dir.join("writer.pid")).unwrap();
        assert!(record.contains(ready), "{name}: {record}");
        assert!(record.contains(r#""startedAt":7"#), "{name}: {record}");
    }
}
