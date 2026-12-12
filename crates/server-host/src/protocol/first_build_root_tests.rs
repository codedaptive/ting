mod integration {
    use super::super::first_build_root::first_build_root;
    use ::host_lock::writer::WriterLockInfo;
    use ::shared::test_repo::TempDir;
    use ::store::location::{database_path_in, index_dir_in};
    use ::store::{Store, StoreBatch};
    use std::path::{Path, PathBuf};

    fn lock_at(dir: &Path, pid: u32) {
        let info = WriterLockInfo {
            pid,
            mode: "cold-build".to_string(),
            started_at: 0,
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
        type Row<'a> = (
            &'a str,
            Option<(u32, &'a str)>,
            Option<(bool, &'a str)>,
            &'a str,
            bool,
            Option<&'a str>,
        );
        let rows: [Row; 11] = [
            ("lock at start", Some((other, "child")), None, "child", false, Some("child")),
            ("lock at an ancestor", Some((other, "")), None, "child/deep", false, Some("")),
            (
                "start is root, lock at start",
                Some((other, "child")),
                None,
                "child",
                true,
                Some("child"),
            ),
            (
                "start is root, lock only at the parent",
                Some((other, "")),
                None,
                "child",
                true,
                None,
            ),
            ("lock held by the test's own pid", Some((own, "child")), None, "child", false, None),
            ("no lock", None, None, "child", false, None),
            ("start below a finished index, no lock", None, Some((true, "")), "child", false, None),
            (
                "lock over a begun, unfinished job at start",
                Some((other, "child")),
                Some((false, "child")),
                "child",
                false,
                Some("child"),
            ),
            (
                "lock over a finished index at start",
                Some((other, "child")),
                Some((true, "child")),
                "child",
                false,
                None,
            ),
            (
                "start is root, lock over a finished index",
                Some((other, "child")),
                Some((true, "child")),
                "child",
                true,
                None,
            ),
            (
                "finished index between start and a first build",
                Some((other, "")),
                Some((true, "child")),
                "child/deep",
                false,
                None,
            ),
        ];
        for (row, lock, index, start, start_is_root, expected) in rows {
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
            let expected: Option<PathBuf> = expected.map(|at| {
                if at.is_empty() {
                    parent.clone()
                } else {
                    parent.join(at)
                }
            });
            assert_eq!(first_build_root(&start, start_is_root, None), expected, "{row}");
        }
    }
}
