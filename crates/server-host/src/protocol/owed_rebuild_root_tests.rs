// codechi:test zit
use super::owed_rebuild_root::owed_rebuild_root;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::TempDir;
use ::store::location::{database_path_in, index_dir_in};
use std::path::Path;

pub(super) fn rebuild_lock(root: &Path, pid: u32) {
    let dir = index_dir_in(root, Some(".named"));
    std::fs::create_dir_all(&dir).unwrap();
    let lock = serde_json::json!({"pid": pid, "mode": "cold-build"});
    std::fs::write(dir.join(REBUILD_LOCK_FILE), lock.to_string()).unwrap();
}

#[test]
fn owed_rebuild_root_stops_at_the_nearest_index() {
    let dead = Some(2_147_483_647);
    for (row, pid, index, start, exact, owed) in [
        ("stale", dead, None, "", true, true),
        ("live", Some(host_lock::lockfile::parent_pid()), None, "", true, false),
        ("initialized", dead, Some(""), "", true, false),
        ("no lock", None, None, "", true, false),
        ("ancestor", dead, None, "child/deep", false, true),
        ("exact", dead, None, "child", true, false),
        ("nearer index", dead, Some("child"), "child/deep", false, false),
    ] {
        let tmp = TempDir::new("owed-rebuild");
        let folder = Some(".named");
        let start = tmp.path.join(start);
        std::fs::create_dir_all(&start).unwrap();
        if let Some(pid) = pid {
            rebuild_lock(&tmp.path, pid);
        }
        if let Some(at) = index {
            let path = database_path_in(&tmp.path.join(at), folder);
            store::Store::open_writer(&path).unwrap().close().unwrap();
        }
        assert_eq!(owed_rebuild_root(&start, exact, folder), owed.then(|| tmp.path.clone()), "{row}");
    }
}
