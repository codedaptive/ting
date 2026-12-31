// codechi:test rit
use super::first_build_root::first_build_root;
use ::host_lock::writer::WriterLockInfo;
use ::shared::test_repo::TempDir;
use ::store::location::{database_path_in, index_dir_in, is_initialized_in};
use ::store::{Store, StoreBatch};
use std::path::{Path, PathBuf};

fn lock_at(dir: &Path, pid: u32) {
    let info = WriterLockInfo {
        pid,
        mode: "cold-build".to_string(),
        started_at: 0,
        state_dir: None,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    };
    let index = index_dir_in(dir, None);
    std::fs::create_dir_all(&index).unwrap();
    std::fs::write(index.join("rebuild.pid"), serde_json::to_string(&info).unwrap()).unwrap();
}

/// Writes `dir`'s default index with one index job begun, and finished when `finished`.
fn index_at(dir: &Path, finished: bool) {
    let writer = Store::open_writer(&database_path_in(dir, None)).unwrap();
    writer.begin_index_job(1_000).unwrap();
    if finished {
        writer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
    }
    writer.close().unwrap();
}

#[test]
fn zit_first_build_root() {
    let other = ::host_lock::lockfile::parent_pid();
    let own = std::process::id();
    type Row<'a> = (&'a str, Option<(u32, &'a str)>, Option<(bool, &'a str)>, Option<&'a str>, &'a str, usize, Option<&'a str>);
    let rows: [Row; 14] = [
        ("lock at start", Some((other, "child")), None, None, "child", usize::MAX, Some("child")),
        ("lock at an ancestor", Some((other, "")), None, None, "child/deep", usize::MAX, Some("")),
        ("start is root, lock at start", Some((other, "child")), None, None, "child", 1, Some("child")),
        ("start is root, lock only at the parent", Some((other, "")), None, None, "child", 1, None),
        ("lock held by the test's own pid", Some((own, "child")), None, None, "child", usize::MAX, None),
        ("no lock", None, None, None, "child", usize::MAX, None),
        ("start below a finished index, no lock", None, Some((true, "")), None, "child", usize::MAX, None),
        ("lock over a begun, unfinished job at start", Some((other, "child")), Some((false, "child")), None, "child", usize::MAX, Some("child")),
        ("lock over a finished index at start", Some((other, "child")), Some((true, "child")), None, "child", usize::MAX, None),
        ("start is root, lock over a finished index", Some((other, "child")), Some((true, "child")), None, "child", 1, None),
        ("finished index between start and a first build", Some((other, "")), Some((true, "child")), None, "child/deep", usize::MAX, None),
        ("a folder called built, with no ccting.db, below a first build", Some((other, "")), None, Some("child"), "child/deep", usize::MAX, None),
        ("lock over a finished ccting.db in a folder called unbuilt", Some((other, "child")), Some((true, "child")), Some("other"), "child", usize::MAX, Some("child")),
        ("bound below the lock", Some((other, "")), None, None, "child/deep", 2, None),
    ];
    for (row, lock, index, built_at, start, levels, expected) in rows {
        let tmp = TempDir::new("first-build-root");
        let parent = tmp.join("parent");
        let start = parent.join(start);
        std::fs::create_dir_all(&start).unwrap();
        if let Some((finished, at)) = index {
            index_at(&parent.join(at), finished);
        }
        if let Some((pid, at)) = lock {
            lock_at(&parent.join(at), pid);
        }
        let expected: Option<PathBuf> = expected.map(|at| if at.is_empty() { parent.clone() } else { parent.join(at) });
        let built = |dir: &Path| match built_at {
            Some(at) => dir == parent.join(at),
            None => is_initialized_in(dir, None),
        };
        assert_eq!(first_build_root(&start, levels, None, &built), expected, "{row}");
    }
}
