// codechi:test rit
use repo_state::git::temp_dir;

use super::mark_writer_ready_in;

fn record_after_marking(pid: u32, stamp: &str) -> String {
    let root = temp_dir("ready-in");
    let dir = root.join("cg-alt");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
        dir.join("writer.pid"),
        format!(r#"{{"pid":{pid},"mode":"test","startedAt":7,"ready":false{stamp}}}"#),
    )
    .unwrap();
    mark_writer_ready_in(&root, Some("cg-alt")).unwrap();
    std::fs::read_to_string(dir.join("writer.pid")).unwrap()
}

#[test]
fn mark_writer_ready_in_marks_only_this_process_record() {
    let rows = [
        ("this process", std::process::id(), r#""ready":true"#),
        ("another process", 1, r#""ready":false"#),
    ];
    for (name, pid, ready) in rows {
        let record = record_after_marking(pid, "");
        assert!(record.contains(ready), "{name}: {record}");
        assert!(record.contains(r#""startedAt":7"#), "{name}: {record}");
    }
}

#[cfg(unix)]
#[test]
fn mark_writer_ready_in_leaves_a_reused_pid_record() {
    let record = record_after_marking(std::process::id(), r#", "pidStart":"another start""#);
    assert!(record.contains(r#""ready":false"#), "{record}");
    assert!(record.contains(r#""startedAt":7"#), "{record}");
}
