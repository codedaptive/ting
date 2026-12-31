// codechi:test rit
//! Tests of `release_writer_lock_in` for a named folder: hand-written records in a temp root's named folder.

use repo_state::git::temp_dir;

use super::release_writer_lock_in;

#[test]
fn release_writer_lock_in_removes_only_this_process_record() {
    let rows: [(&str, u32, bool); 2] = [("this process", std::process::id(), false), ("another process", 1, true)];
    for (name, pid, kept) in rows {
        let root = temp_dir("release-in");
        let dir = std::fs::canonicalize(&root).unwrap().join("cg-alt");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("writer.pid"), format!(r#"{{"pid":{pid},"mode":"test"}}"#)).unwrap();
        release_writer_lock_in(&root, Some("cg-alt"), "writer.pid");
        assert_eq!(dir.join("writer.pid").exists(), kept, "{name}");
    }
}
