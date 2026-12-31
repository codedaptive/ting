// codechi:test rit
use super::test_lock_records::{put, record};
use super::{rebuild_in_progress_in, RebuildInProgress};
use ::shared::test_repo::TempDir;
use ::store::location::{database_path_in, index_dir_in, is_initialized_in};
use ::store::{Store, StoreBatch};

mod integration {
    use super::*;

    #[derive(Clone, Copy)]
    enum Index {
        None,
        Begun,
        Finished,
    }

    #[test]
    fn zit_rebuild_in_progress_in() {
        let rows = [
            ("lock held, no index", true, Index::None, None, Some(RebuildInProgress::FirstBuild)),
            ("lock held, begun job, none finished", true, Index::Begun, None, Some(RebuildInProgress::FirstBuild)),
            ("lock held, finished job", true, Index::Finished, None, Some(RebuildInProgress::OverFinishedIndex)),
            ("lock held, no ccting.db, caller says built", true, Index::None, Some(true), Some(RebuildInProgress::OverFinishedIndex)),
            ("lock held, finished job, caller says not built", true, Index::Finished, Some(false), Some(RebuildInProgress::FirstBuild)),
            ("no lock, finished job", false, Index::Finished, None, None),
            ("no lock, no index", false, Index::None, None, None),
        ];
        for (case, held, index, caller_says, expected) in rows {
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
                put(&index_dir_in(&root, None).join("rebuild.pid"), &record(1));
            }
            let built = || caller_says.unwrap_or_else(|| is_initialized_in(&root, None));
            assert_eq!(rebuild_in_progress_in(&root, None, built), expected, "{case}");
        }
    }
}
