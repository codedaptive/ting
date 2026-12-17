// codechi:test rit
use super::test_lock_records::{put, record};
use super::{rebuild_in_progress_in, RebuildInProgress};
use ::shared::test_repo::TempDir;
use ::store::location::{database_path_in, index_dir_in};
use ::store::{Store, StoreBatch};

mod integration {
    use super::*;

    /// The index a row leaves in the default folder before the lock is read.
    #[derive(Clone, Copy)]
    enum Index {
        None,
        Begun,
        Finished,
    }

    #[test]
    fn zit_rebuild_in_progress_in() {
        // (case, rebuild lock held by pid 1, the index in the folder, expected)
        let rows = [
            ("lock held, no index", true, Index::None, Some(RebuildInProgress::FirstBuild)),
            ("lock held, begun job, none finished", true, Index::Begun, Some(RebuildInProgress::FirstBuild)),
            ("lock held, finished job", true, Index::Finished, Some(RebuildInProgress::OverFinishedIndex)),
            ("no lock, finished job", false, Index::Finished, None),
            ("no lock, no index", false, Index::None, None),
        ];
        for (case, held, index, expected) in rows {
            let tmp = TempDir::new("rebuild-in-progress-in");
            let root = tmp.join("p");
            std::fs::create_dir_all(&root).unwrap();
            if !matches!(index, Index::None) {
                let writer = Store::open_writer(&database_path_in(&root, None)).unwrap();
                writer.begin_index_job(1_000).unwrap();
                if matches!(index, Index::Finished) {
                    writer.finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
                }
                writer.close().unwrap();
            }
            if held {
                // pid 1 is alive and never this process, so the lock is another process's.
                put(&index_dir_in(&root, None).join("rebuild.pid"), &record(1));
            }
            assert_eq!(rebuild_in_progress_in(&root, None), expected, "{case}");
        }
    }
}
